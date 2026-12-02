//! Salle des casse-têtes, jeux 4 : petits marcheurs à sauver, robot à programmer, dominos en chaîne, la balance,
//! guerre des fourmis, échecs à 4, pièces à retourner, rails hexagonaux, le compte du jour, l'intrus, suites logiques.
use crate::arcade::*;
use crate::casse1::{bravo, cadre, case_sous};
use eframe::egui::Color32;
use std::collections::HashMap;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🚶 Sauve les marcheurs", aide: "Les petits marcheurs avancent tout droit. Choisis un métier en bas puis clique un marcheur. Amène-en assez à la porte.", creer: || Box::new(Marcheurs::new()) },
        Def { nom: "🤖 Robot à programmer", aide: "Écris le programme avec les boutons (clic sur une instruction : l'enlever), puis « Lancer ». Le robot doit allumer toutes les lampes.", creer: || Box::new(Robot::new()) },
        Def { nom: "🀱 Dominos en chaîne", aide: "Pose tes dominos sur les cases vides (clic) pour que la chaîne aille jusqu'à la cloche, puis « Pousser ».", creer: || Box::new(ChuteDominos::new()) },
        Def { nom: "⚖ La balance", aide: "Une pièce est fausse. Clique les pièces pour les mettre à gauche, à droite ou les enlever, puis « Peser ». Trouve-la en peu de pesées.", creer: || Box::new(Pesee::new()) },
        Def { nom: "🐜 Guerre des fourmis", aide: "Fais naître des ouvrières (elles ramènent la nourriture) et des soldats. Clique le terrain pour envoyer tes soldats. Détruis la fourmilière rouge.", creer: || Box::new(Fourmis::new()) },
        Def { nom: "♛ Échecs à 4", aide: "Tu es rouge, en bas, contre 3 ordis. Pas d'échec : il faut prendre le roi. Le dernier roi debout gagne.", creer: || Box::new(Echecs4::new()) },
        Def { nom: "🪙 Pièces à retourner", aide: "Clique une pièce : elle et les suivantes (le nombre est indiqué) se retournent. Mets toutes les pièces côté pile (doré).", creer: || Box::new(Pieces::new()) },
        Def { nom: "🚂 Rails hexagonaux", aide: "Clique les cases pour tourner les rails, puis « Départ ! ». Le train doit aller de la gare verte à la gare rouge.", creer: || Box::new(Rails::new()) },
        Def { nom: "📅 Le compte du jour", aide: "Le même tirage pour toute la famille, une fois par jour. Tape ton prénom, puis atteins le nombre avec + − × ÷. Le plus rapide gagne.", creer: || Box::new(CompteDuJour::new()) },
        Def { nom: "🙃 L'intrus", aide: "Un des mots n'est pas comme les autres : clique-le. 60 secondes.", creer: || Box::new(Intrus::new()) },
        Def { nom: "🔢 Suites logiques", aide: "Trouve le nombre suivant, tape-le, puis Entrée. 3 vies.", creer: || Box::new(Suites::new()) },
    ]
}

fn melanger<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, de(i + 1));
    }
}

// ---------------- Sauve les marcheurs ----------------

const MW: usize = 80;
const MH: usize = 45;
const PX: f32 = 8.0;

#[derive(Clone, Copy, PartialEq)]
enum Metier {
    Marche,
    Bloque,
    Batit(u8),
    Perce(u8),
    Creuse(u8),
}

struct Marcheur {
    x: i32,
    y: i32,
    dir: i32,
    chute: i32,
    metier: Metier,
    attente: u8,
    vivant: bool,
    sauve: bool,
}

pub struct Marcheurs {
    sol: Vec<bool>,
    mortel: Vec<bool>,
    entree: (i32, i32),
    porte: (i32, i32),
    gens: Vec<Marcheur>,
    a_venir: u32,
    minuterie: f32,
    pas: f32,
    outils: [u32; 4],
    choisi: usize,
    besoin: u32,
    total: u32,
    niveau: u32,
    sauves_total: i64,
    fin: Option<bool>,
}

impl Marcheurs {
    pub fn new() -> Self {
        let mut m = Marcheurs { sol: vec![], mortel: vec![], entree: (0, 0), porte: (0, 0), gens: vec![], a_venir: 0, minuterie: 0.0, pas: 0.0, outils: [0; 4], choisi: 0, besoin: 0, total: 0, niveau: 1, sauves_total: 0, fin: None };
        m.generer();
        m
    }
    fn plein(&self, x: i32, y: i32) -> bool {
        x < 0 || x >= MW as i32 || (y >= 0 && y < MH as i32 && self.sol[y as usize * MW + x as usize])
    }
    fn mettre(&mut self, x: i32, y: i32, v: bool) {
        if x > 0 && x < MW as i32 - 1 && y >= 0 && y < MH as i32 {
            self.sol[y as usize * MW + x as usize] = v;
        }
    }
    fn generer(&mut self) {
        self.sol = vec![false; MW * MH];
        self.mortel = vec![false; MW];
        let f0 = 30;
        for x in 0..MW as i32 {
            for y in f0..MH as i32 {
                self.mettre(x, y, true);
            }
        }
        for y in 0..MH {
            self.sol[y * MW] = true;
            self.sol[y * MW + MW - 1] = true;
        }
        let mut besoins = [1u32, 1, 1, 1];
        let n_obstacles = (1 + self.niveau as usize).min(3);
        let mut sortes = vec![0, 1, 2];
        melanger(&mut sortes);
        for (i, &s) in sortes.iter().take(n_obstacles).enumerate() {
            let a = 18 + i as i32 * 16 + de(4) as i32;
            match s {
                0 => {
                    // mur : à percer
                    for x in a..a + 4 {
                        for y in f0 - 12..f0 {
                            self.mettre(x, y, true);
                        }
                    }
                    besoins[2] += 1;
                }
                1 => {
                    // trou mortel : à franchir avec un pont
                    for x in a..a + 6 {
                        for y in f0..MH as i32 {
                            self.mettre(x, y, false);
                        }
                        self.mortel[x as usize] = true;
                    }
                    besoins[1] += 2;
                }
                _ => {
                    // marche haute : un escalier pour monter
                    for x in a..MW as i32 - 1 {
                        for y in f0 - 4..f0 {
                            self.mettre(x, y, true);
                        }
                    }
                    besoins[1] += 1;
                }
            }
        }
        // la porte, sur le sol ou sous un plancher épais (à creuser)
        let haut = (0..MH as i32).find(|&y| self.plein(74, y)).unwrap_or(f0);
        if self.niveau >= 2 && rnd() < 0.5 {
            for x in 64..MW as i32 - 1 {
                for y in haut + 4..haut + 10 {
                    self.mettre(x, y, false);
                }
            }
            self.porte = (74, haut + 9);
            besoins[3] += 1;
        } else {
            self.porte = (74, haut - 1);
        }
        self.entree = (5, f0 - 8);
        self.outils = [besoins[0] + 1, besoins[1] + 2, besoins[2] + 1, besoins[3] + 1];
        self.total = 16;
        self.besoin = (8 + self.niveau).min(14);
        self.a_venir = self.total;
        self.gens.clear();
        self.minuterie = 0.0;
        self.fin = None;
    }
    fn avancer(&mut self, i: usize) {
        let bloqueurs: Vec<(i32, i32)> = self.gens.iter().filter(|g| g.vivant && !g.sauve && g.metier == Metier::Bloque).map(|g| (g.x, g.y)).collect();
        let g = &self.gens[i];
        let (x, y, dir) = (g.x, g.y, g.dir);
        if (x - self.porte.0).abs() <= 1 && (y - self.porte.1).abs() <= 2 {
            self.gens[i].sauve = true;
            return;
        }
        if y >= MH as i32 - 1 {
            self.gens[i].vivant = false;
            return;
        }
        if !self.plein(x, y + 1) {
            if !matches!(g.metier, Metier::Bloque) {
                self.gens[i].metier = Metier::Marche;
            }
            self.gens[i].y += 1;
            self.gens[i].chute += 1;
            return;
        }
        if self.gens[i].chute > 11 {
            self.gens[i].vivant = false;
            return;
        }
        self.gens[i].chute = 0;
        match self.gens[i].metier {
            Metier::Bloque => {}
            Metier::Batit(n) => {
                self.gens[i].attente += 1;
                if self.gens[i].attente < 4 {
                    return;
                }
                self.gens[i].attente = 0;
                if self.plein(x + dir, y - 1) || self.plein(x + 2 * dir, y - 1) {
                    self.gens[i].metier = Metier::Marche;
                    self.gens[i].dir = -dir;
                    return;
                }
                self.mettre(x + dir, y, true);
                self.mettre(x + 2 * dir, y, true);
                self.gens[i].x += 2 * dir;
                self.gens[i].y -= 1;
                self.gens[i].metier = if n <= 1 { Metier::Marche } else { Metier::Batit(n - 1) };
            }
            Metier::Perce(n) => {
                self.gens[i].attente += 1;
                if self.gens[i].attente < 2 {
                    return;
                }
                self.gens[i].attente = 0;
                for dy in 0..4 {
                    self.mettre(x + dir, y - dy, false);
                }
                self.gens[i].x += dir;
                let devant = (1..4).any(|k| (0..4).any(|dy| self.plein(x + dir + k * dir, y - dy)));
                if !devant || n <= 1 {
                    self.gens[i].metier = Metier::Marche;
                } else {
                    self.gens[i].metier = Metier::Perce(n - 1);
                }
            }
            Metier::Creuse(n) => {
                self.gens[i].attente += 1;
                if self.gens[i].attente < 3 {
                    return;
                }
                self.gens[i].attente = 0;
                for dx in -1..=1 {
                    self.mettre(x + dx, y + 1, false);
                }
                self.gens[i].y += 1;
                self.gens[i].metier = if n <= 1 { Metier::Marche } else { Metier::Creuse(n - 1) };
            }
            Metier::Marche => {
                let nx = x + dir;
                if bloqueurs.iter().any(|&(bx, by)| (bx - nx).abs() <= 1 && (by - y).abs() <= 2 && (bx, by) != (x, y)) {
                    self.gens[i].dir = -dir;
                    return;
                }
                let mut ny = y;
                while self.plein(nx, ny) && y - ny < 3 {
                    ny -= 1;
                }
                if self.plein(nx, ny) || self.plein(nx, ny - 1) || self.plein(nx, ny - 2) {
                    self.gens[i].dir = -dir;
                } else {
                    self.gens[i].x = nx;
                    self.gens[i].y = ny;
                }
            }
        }
    }
    fn sauves(&self) -> u32 {
        self.gens.iter().filter(|g| g.sauve).count() as u32
    }
}

const METIERS: [&str; 4] = ["✋ Bloqueur", "🧱 Bâtisseur", "⛏ Perceur", "🕳 Creuseur"];

impl Jeu for Marcheurs {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(gagne) = self.fin {
            if e.clic {
                if gagne {
                    self.niveau += 1;
                }
                self.generer();
            }
            return;
        }
        if e.clic {
            if let Some(s) = e.souris {
                if s.y > 362.0 {
                    for k in 0..4 {
                        if dans(s.x, s.y, 6.0 + k as f32 * 112.0, 364.0, 106.0, 32.0) {
                            self.choisi = k;
                        }
                    }
                    if dans(s.x, s.y, 460.0, 364.0, 80.0, 32.0) {
                        self.generer();
                    }
                } else if self.outils[self.choisi] > 0 {
                    let proche = self.gens.iter().enumerate().filter(|(_, g)| g.vivant && !g.sauve && g.metier == Metier::Marche && g.chute == 0)
                        .min_by(|a, b| dist((s.x, s.y), (a.1.x as f32 * PX, a.1.y as f32 * PX)).total_cmp(&dist((s.x, s.y), (b.1.x as f32 * PX, b.1.y as f32 * PX))))
                        .map(|(i, g)| (i, dist((s.x, s.y), (g.x as f32 * PX + 4.0, g.y as f32 * PX))));
                    if let Some((i, d)) = proche {
                        if d < 18.0 {
                            self.gens[i].metier = match self.choisi {
                                0 => Metier::Bloque,
                                1 => Metier::Batit(6),
                                2 => Metier::Perce(30),
                                _ => Metier::Creuse(12),
                            };
                            self.gens[i].attente = 0;
                            self.outils[self.choisi] -= 1;
                        }
                    }
                }
            }
        }
        self.minuterie -= dt;
        if self.a_venir > 0 && self.minuterie <= 0.0 {
            self.minuterie = 1.4;
            self.a_venir -= 1;
            self.gens.push(Marcheur { x: self.entree.0, y: self.entree.1, dir: 1, chute: 0, metier: Metier::Marche, attente: 0, vivant: true, sauve: false });
        }
        self.pas += dt;
        while self.pas > 0.07 {
            self.pas -= 0.07;
            for i in 0..self.gens.len() {
                if self.gens[i].vivant && !self.gens[i].sauve {
                    self.avancer(i);
                }
            }
        }
        let actifs = self.gens.iter().filter(|g| g.vivant && !g.sauve && g.metier != Metier::Bloque).count();
        let bloques = self.gens.iter().filter(|g| g.vivant && !g.sauve && g.metier == Metier::Bloque).count() as u32;
        let perdus = self.gens.iter().filter(|g| !g.vivant).count() as u32;
        if self.a_venir == 0 && actifs == 0 {
            let s = self.sauves();
            self.sauves_total += s as i64;
            self.fin = Some(s >= self.besoin);
        } else if self.total - perdus - bloques < self.besoin {
            self.fin = Some(false);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(20, 22, 40));
        for y in 0..MH {
            for x in 0..MW {
                if self.sol[y * MW + x] {
                    let c = if (x + y) % 3 == 0 { rgb(150, 100, 60) } else { rgb(130, 85, 50) };
                    t.rect(x as f32 * PX, y as f32 * PX, PX, PX, c);
                }
            }
        }
        for (x, m) in self.mortel.iter().enumerate() {
            if *m {
                t.rect(x as f32 * PX, (MH - 3) as f32 * PX, PX, 3.0 * PX, rgb(40, 90, 200));
            }
        }
        let (ex, ey) = (self.entree.0 as f32 * PX, self.entree.1 as f32 * PX);
        t.rect(ex - 12.0, ey - 16.0, 32.0, 10.0, rgb(120, 120, 130));
        let (px, py) = (self.porte.0 as f32 * PX, self.porte.1 as f32 * PX);
        t.rect(px - 10.0, py - 22.0, 28.0, 30.0, rgb(250, 200, 60));
        t.rect(px - 4.0, py - 14.0, 16.0, 22.0, rgb(60, 30, 10));
        for g in self.gens.iter().filter(|g| g.vivant && !g.sauve) {
            let (x, y) = (g.x as f32 * PX + 4.0, g.y as f32 * PX + PX);
            t.rect(x - 2.0, y - 10.0, 4.0, 7.0, rgb(60, 90, 230));
            t.rond(x, y - 13.0, 3.0, rgb(250, 210, 170));
            t.rond(x + g.dir as f32, y - 16.0, 2.5, rgb(60, 200, 80));
            t.trait_(x - 1.5, y - 3.0, x - 2.0 - g.dir as f32, y, 1.5, rgb(60, 90, 230));
            t.trait_(x + 1.5, y - 3.0, x + 2.0, y, 1.5, rgb(60, 90, 230));
            if g.metier == Metier::Bloque {
                t.trait_(x - 6.0, y - 9.0, x + 6.0, y - 9.0, 2.0, rgb(250, 230, 120));
            }
        }
        for k in 0..4 {
            let x = 6.0 + k as f32 * 112.0;
            t.rect_rond(x, 364.0, 106.0, 32.0, 6.0, if self.choisi == k { rgb(250, 190, 60) } else { rgb(70, 75, 100) });
            t.texte(x + 53.0, 380.0, &format!("{} {}", METIERS[k], self.outils[k]), 12.0, Color32::WHITE);
        }
        t.rect_rond(460.0, 364.0, 80.0, 32.0, 6.0, rgb(150, 70, 60));
        t.texte(500.0, 380.0, "↺ Refaire", 12.0, Color32::WHITE);
        t.texte(590.0, 374.0, &format!("{} / {}", self.sauves(), self.besoin), 15.0, rgb(150, 255, 150));
        t.texte(590.0, 390.0, &format!("Niveau {}", self.niveau), 11.0, gris(200));
        if let Some(g) = self.fin {
            bravo(t, if g { "Assez de marcheurs sauvés ! Clique pour le niveau suivant" } else { "Pas assez de marcheurs sauvés. Clique pour réessayer" });
        }
    }
    fn score(&self) -> i64 {
        self.sauves_total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Robot à programmer ----------------

const RW: usize = 8;
const RH: usize = 6;
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

pub struct Robot {
    murs: [[bool; RW]; RH],
    lampes: Vec<(i32, i32)>,
    allumees: Vec<bool>,
    depart: ((i32, i32), usize),
    pos: ((i32, i32), usize),
    prog: Vec<u8>,
    pc: Option<usize>,
    minuterie: f32,
    resultat: Option<bool>,
    niveau: usize,
}

const INSTR: [&str; 4] = ["⬆ Avancer", "↺ Gauche", "↻ Droite", "💡 Allumer"];

impl Robot {
    pub fn new() -> Self {
        let mut r = Robot { murs: [[false; RW]; RH], lampes: vec![], allumees: vec![], depart: ((0, 0), 0), pos: ((0, 0), 0), prog: vec![], pc: None, minuterie: 0.0, resultat: None, niveau: 1 };
        r.generer();
        r
    }
    fn generer(&mut self) {
        let mut p = (de(RW) as i32, de(RH) as i32);
        let mut d = de(4);
        self.depart = (p, d);
        let mut chemin = vec![p];
        let pas = 4 + self.niveau.min(6) * 2;
        for _ in 0..pas {
            if rnd() < 0.35 {
                d = (d + if rnd() < 0.5 { 1 } else { 3 }) % 4;
            }
            let n = (p.0 + DIRS[d].0, p.1 + DIRS[d].1);
            if n.0 < 0 || n.1 < 0 || n.0 >= RW as i32 || n.1 >= RH as i32 {
                d = (d + 1) % 4;
                continue;
            }
            p = n;
            chemin.push(p);
        }
        let mut lampes: Vec<(i32, i32)> = chemin[1..].to_vec();
        lampes.dedup();
        melanger(&mut lampes);
        lampes.truncate((1 + self.niveau / 2).min(4));
        if !lampes.contains(&p) && p != self.depart.0 {
            lampes.push(p);
        }
        lampes.sort();
        lampes.dedup();
        if lampes.is_empty() {
            return self.generer();
        }
        self.murs = [[false; RW]; RH];
        for _ in 0..(4 + self.niveau) {
            let (x, y) = (de(RW) as i32, de(RH) as i32);
            if !chemin.contains(&(x, y)) {
                self.murs[y as usize][x as usize] = true;
            }
        }
        self.allumees = vec![false; lampes.len()];
        self.lampes = lampes;
        self.pos = self.depart;
        self.prog.clear();
        self.pc = None;
        self.resultat = None;
    }
    fn executer(&mut self, i: u8) {
        let ((x, y), d) = self.pos;
        match i {
            0 => {
                let n = (x + DIRS[d].0, y + DIRS[d].1);
                if n.0 >= 0 && n.1 >= 0 && n.0 < RW as i32 && n.1 < RH as i32 && !self.murs[n.1 as usize][n.0 as usize] {
                    self.pos.0 = n;
                }
            }
            1 => self.pos.1 = (d + 3) % 4,
            2 => self.pos.1 = (d + 1) % 4,
            _ => {
                if let Some(k) = self.lampes.iter().position(|&l| l == (x, y)) {
                    self.allumees[k] = !self.allumees[k];
                }
            }
        }
    }
}

impl Jeu for Robot {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(ok) = self.resultat {
            if e.clic {
                if ok {
                    self.niveau += 1;
                    self.generer();
                } else {
                    self.resultat = None;
                    self.pos = self.depart;
                    self.allumees.iter_mut().for_each(|a| *a = false);
                }
            }
            return;
        }
        if let Some(pc) = self.pc {
            self.minuterie -= dt;
            if self.minuterie <= 0.0 {
                self.minuterie = 0.35;
                if pc < self.prog.len() {
                    self.executer(self.prog[pc]);
                    self.pc = Some(pc + 1);
                } else {
                    self.pc = None;
                    self.resultat = Some(self.allumees.iter().all(|a| *a));
                }
            }
            return;
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        for k in 0..4 {
            if dans(s.x, s.y, 400.0 + (k % 2) as f32 * 118.0, 20.0 + (k / 2) as f32 * 40.0, 112.0, 34.0) && self.prog.len() < 24 {
                self.prog.push(k as u8);
            }
        }
        for i in 0..self.prog.len() {
            let (x, y) = (400.0 + (i % 6) as f32 * 38.0, 120.0 + (i / 6) as f32 * 38.0);
            if dans(s.x, s.y, x, y, 34.0, 34.0) {
                self.prog.remove(i);
                return;
            }
        }
        if dans(s.x, s.y, 400.0, 300.0, 110.0, 40.0) && !self.prog.is_empty() {
            self.pos = self.depart;
            self.allumees.iter_mut().for_each(|a| *a = false);
            self.pc = Some(0);
            self.minuterie = 0.3;
        }
        if dans(s.x, s.y, 520.0, 300.0, 110.0, 40.0) {
            self.prog.clear();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 34, 52));
        let (ox, oy, c) = cadre(RW, RH, 10.0, 20.0, 370.0, 360.0);
        for y in 0..RH {
            for x in 0..RW {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                t.rect(px + 1.0, py + 1.0, c - 2.0, c - 2.0, if self.murs[y][x] { rgb(90, 70, 60) } else { rgb(70, 80, 110) });
            }
        }
        for (k, &(x, y)) in self.lampes.iter().enumerate() {
            let (px, py) = (ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c);
            if self.allumees[k] {
                t.rond(px, py, c * 0.45, Color32::from_rgba_unmultiplied(255, 230, 80, 60));
            }
            t.rond(px, py, c * 0.2, if self.allumees[k] { rgb(255, 230, 80) } else { rgb(60, 60, 80) });
            t.cercle(px, py, c * 0.2, 2.0, rgb(255, 230, 80));
        }
        let ((x, y), d) = self.pos;
        let (px, py) = (ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c);
        t.rect_rond(px - c * 0.3, py - c * 0.3, c * 0.6, c * 0.6, 6.0, rgb(200, 210, 230));
        let (dx, dy) = (DIRS[d].0 as f32, DIRS[d].1 as f32);
        t.rond(px + dx * c * 0.22, py + dy * c * 0.22, c * 0.1, rgb(60, 200, 255));
        for (k, n) in INSTR.iter().enumerate() {
            let (bx, by) = (400.0 + (k % 2) as f32 * 118.0, 20.0 + (k / 2) as f32 * 40.0);
            t.rect_rond(bx, by, 112.0, 34.0, 6.0, rgb(80, 110, 170));
            t.texte(bx + 56.0, by + 17.0, n, 13.0, Color32::WHITE);
        }
        for (i, &ins) in self.prog.iter().enumerate() {
            let (x, y) = (400.0 + (i % 6) as f32 * 38.0, 120.0 + (i / 6) as f32 * 38.0);
            let actif = self.pc.is_some_and(|p| p == i + 1);
            t.rect_rond(x, y, 34.0, 34.0, 5.0, if actif { rgb(250, 190, 60) } else { rgb(220, 225, 240) });
            t.texte(x + 17.0, y + 17.0, ["⬆", "↺", "↻", "💡"][ins as usize], 16.0, gris(30));
        }
        t.rect_rond(400.0, 300.0, 110.0, 40.0, 8.0, rgb(60, 170, 90));
        t.texte(455.0, 320.0, "▶ Lancer", 15.0, Color32::WHITE);
        t.rect_rond(520.0, 300.0, 110.0, 40.0, 8.0, rgb(150, 70, 60));
        t.texte(575.0, 320.0, "🗑 Effacer", 15.0, Color32::WHITE);
        t.texte(515.0, 360.0, &format!("Niveau {} · {} instructions", self.niveau, self.prog.len()), 13.0, gris(200));
        if let Some(ok) = self.resultat {
            bravo(t, if ok { "Toutes les lampes sont allumées ! Clique pour la suite" } else { "Il reste des lampes éteintes. Clique pour corriger le programme" });
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + (self.resultat == Some(true)) as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Dominos en chaîne ----------------

const DW: usize = 14;
const DH: usize = 9;

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Vide,
    Rocher,
    Domino,
    Pose,
    Tombe,
}

pub struct ChuteDominos {
    g: [[Case; DW]; DH],
    depart: (usize, usize),
    cloche: (usize, usize),
    stock: u32,
    chute: Option<f32>,
    resultat: Option<bool>,
    niveau: u32,
}

impl ChuteDominos {
    pub fn new() -> Self {
        let mut c = ChuteDominos { g: [[Case::Vide; DW]; DH], depart: (0, 0), cloche: (0, 0), stock: 0, chute: None, resultat: None, niveau: 1 };
        c.generer();
        c
    }
    fn generer(&mut self) {
        let mut g = [[Case::Vide; DW]; DH];
        let mut p = (1usize, 1 + de(DH - 2));
        let mut chemin = vec![p];
        for _ in 0..200 {
            let mut v = vec![];
            for (dx, dy) in [(1i32, 0i32), (0, 1), (0, -1), (1, 0), (1, 0)] {
                let (nx, ny) = (p.0 as i32 + dx, p.1 as i32 + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < DW && (ny as usize) < DH {
                    let n = (nx as usize, ny as usize);
                    // pas de case voisine déjà sur le chemin (sauf celle d'où on vient)
                    let voisins = chemin.iter().filter(|c| (c.0 as i32 - nx).abs() + (c.1 as i32 - ny).abs() == 1).count();
                    if !chemin.contains(&n) && voisins == 1 {
                        v.push(n);
                    }
                }
            }
            if v.is_empty() || p.0 >= DW - 2 {
                break;
            }
            p = v[de(v.len())];
            chemin.push(p);
        }
        if chemin.len() < 10 {
            return self.generer();
        }
        for &(x, y) in &chemin {
            g[y][x] = Case::Domino;
        }
        let trous = (2 + self.niveau as usize / 2).min(chemin.len() / 3);
        let mut ids: Vec<usize> = (2..chemin.len() - 1).collect();
        melanger(&mut ids);
        for &i in ids.iter().take(trous) {
            let (x, y) = chemin[i];
            g[y][x] = Case::Vide;
        }
        for _ in 0..(18 + self.niveau as usize * 2) {
            let (x, y) = (de(DW), de(DH));
            if !chemin.contains(&(x, y)) {
                g[y][x] = Case::Rocher;
            }
        }
        for _ in 0..6 {
            let (x, y) = (de(DW), de(DH));
            if g[y][x] == Case::Vide && !chemin.contains(&(x, y)) {
                g[y][x] = Case::Domino;
            }
        }
        self.depart = chemin[0];
        self.cloche = *chemin.last().unwrap();
        g[self.cloche.1][self.cloche.0] = Case::Vide;
        self.g = g;
        self.stock = trous as u32;
        self.chute = None;
        self.resultat = None;
    }
    fn effacer_chute(&mut self) {
        for l in &mut self.g {
            for c in l.iter_mut() {
                if *c == Case::Tombe {
                    *c = Case::Domino;
                }
            }
        }
    }
}

impl Jeu for ChuteDominos {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(ok) = self.resultat {
            if e.clic {
                if ok {
                    self.niveau += 1;
                    self.generer();
                } else {
                    self.resultat = None;
                    self.effacer_chute();
                }
            }
            return;
        }
        if let Some(ref mut m) = self.chute {
            *m -= dt;
            if *m > 0.0 {
                return;
            }
            *m = 0.12;
            let mut nouveaux = vec![];
            for y in 0..DH {
                for x in 0..DW {
                    if self.g[y][x] != Case::Tombe {
                        continue;
                    }
                    for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx >= 0 && ny >= 0 && (nx as usize) < DW && (ny as usize) < DH {
                            let (nx, ny) = (nx as usize, ny as usize);
                            if matches!(self.g[ny][nx], Case::Domino | Case::Pose) {
                                nouveaux.push((nx, ny));
                            }
                            if (nx, ny) == self.cloche {
                                self.resultat = Some(true);
                            }
                        }
                    }
                }
            }
            if self.resultat.is_some() {
                self.chute = None;
                return;
            }
            if nouveaux.is_empty() {
                self.chute = None;
                self.resultat = Some(false);
            }
            for (x, y) in nouveaux {
                self.g[y][x] = Case::Tombe;
            }
            return;
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 470.0, 360.0, 160.0, 34.0) {
            let (x, y) = self.depart;
            self.g[y][x] = Case::Tombe;
            self.chute = Some(0.12);
            return;
        }
        let (ox, oy, c) = cadre(DW, DH, 10.0, 30.0, 620.0, 320.0);
        if let Some((x, y)) = case_sous(e, ox, oy, c, DW, DH) {
            match self.g[y][x] {
                Case::Vide if self.stock > 0 && (x, y) != self.cloche => {
                    self.g[y][x] = Case::Pose;
                    self.stock -= 1;
                }
                Case::Pose => {
                    self.g[y][x] = Case::Vide;
                    self.stock += 1;
                }
                _ => {}
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(235, 225, 205));
        let (ox, oy, c) = cadre(DW, DH, 10.0, 30.0, 620.0, 320.0);
        for y in 0..DH {
            for x in 0..DW {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                t.cadre(px, py, c, c, 0.5, gris(205));
                let (cx, cy) = (px + c / 2.0, py + c / 2.0);
                match self.g[y][x] {
                    Case::Rocher => t.rond(cx, cy, c * 0.4, rgb(120, 115, 110)),
                    Case::Domino | Case::Pose => {
                        let col = if self.g[y][x] == Case::Pose { rgb(40, 110, 210) } else { gris(30) };
                        t.rect_rond(cx - c * 0.15, cy - c * 0.38, c * 0.3, c * 0.76, 2.0, col);
                        t.rond(cx, cy - c * 0.15, 2.0, Color32::WHITE);
                        t.rond(cx, cy + c * 0.15, 2.0, Color32::WHITE);
                    }
                    Case::Tombe => t.rect_rond(cx - c * 0.38, cy - c * 0.15, c * 0.76, c * 0.3, 2.0, gris(90)),
                    Case::Vide => {}
                }
                if (x, y) == self.depart {
                    t.texte(cx, py + 6.0, "▶", 10.0, rgb(60, 160, 60));
                }
            }
        }
        let (bx, by) = (ox + (self.cloche.0 as f32 + 0.5) * c, oy + (self.cloche.1 as f32 + 0.5) * c);
        t.texte(bx, by, "🔔", c * 0.7, rgb(230, 170, 30));
        t.texte(320.0, 14.0, &format!("Niveau {} · dominos à poser : {}", self.niveau, self.stock), 15.0, gris(40));
        t.rect_rond(470.0, 360.0, 160.0, 34.0, 8.0, rgb(60, 160, 80));
        t.texte(550.0, 377.0, "👉 Pousser", 16.0, Color32::WHITE);
        if let Some(ok) = self.resultat {
            bravo(t, if ok { "Ding ! La cloche a sonné. Clique pour la suite" } else { "La chaîne s'est arrêtée. Clique pour corriger" });
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + (self.resultat == Some(true)) as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- La balance ----------------

pub struct Pesee {
    niveau: usize,
    n: usize,
    pesees_max: u32,
    lourde_connue: bool,
    fausse: usize,
    plus_lourde: bool,
    place: Vec<u8>,
    historique: Vec<(Vec<usize>, Vec<usize>, i8)>,
    devine: bool,
    choix_lourd: bool,
    resultat: Option<bool>,
    message: String,
    trouvees: i64,
}

impl Pesee {
    pub fn new() -> Self {
        Self::niveau(0, 0)
    }
    fn niveau(niveau: usize, trouvees: i64) -> Self {
        let (n, pesees_max, lourde_connue) = [(8, 2, true), (9, 2, true), (12, 3, false)][niveau % 3];
        Pesee {
            niveau,
            n,
            pesees_max,
            lourde_connue,
            fausse: de(n),
            plus_lourde: lourde_connue || rnd() < 0.5,
            place: vec![0; n],
            historique: vec![],
            devine: false,
            choix_lourd: true,
            resultat: None,
            message: if lourde_connue { format!("{n} pièces, une est plus lourde. {pesees_max} pesées.") } else { format!("{n} pièces, une est plus lourde OU plus légère. {pesees_max} pesées.") },
            trouvees,
        }
    }
    fn piece(i: usize) -> (f32, f32) {
        (40.0 + (i % 12) as f32 * 48.0, 300.0)
    }
}

impl Jeu for Pesee {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if let Some(ok) = self.resultat {
            *self = Pesee::niveau(if ok { self.niveau + 1 } else { self.niveau }, self.trouvees);
            return;
        }
        let Some(s) = e.souris else { return };
        for i in 0..self.n {
            let (x, y) = Self::piece(i);
            if dist((s.x, s.y), (x, y)) < 20.0 {
                if self.devine {
                    let ok = i == self.fausse && (self.lourde_connue || self.choix_lourd == self.plus_lourde);
                    if ok {
                        self.trouvees += 1;
                    }
                    self.resultat = Some(ok);
                    return;
                }
                self.place[i] = (self.place[i] + 1) % 3;
            }
        }
        if dans(s.x, s.y, 20.0, 350.0, 130.0, 36.0) && !self.devine {
            if self.historique.len() as u32 >= self.pesees_max {
                self.message = "Plus de pesée ! Clique « Je sais »".into();
                return;
            }
            let g: Vec<usize> = (0..self.n).filter(|&i| self.place[i] == 1).collect();
            let d: Vec<usize> = (0..self.n).filter(|&i| self.place[i] == 2).collect();
            if g.len() != d.len() || g.is_empty() {
                self.message = "Mets autant de pièces de chaque côté".into();
                return;
            }
            let poids = |v: &Vec<usize>| v.iter().map(|&i| if i == self.fausse { if self.plus_lourde { 11 } else { 9 } } else { 10 }).sum::<i32>();
            let r = (poids(&g) - poids(&d)).signum() as i8;
            self.historique.push((g, d, r));
            self.message = match r {
                1 => "La gauche est plus lourde".into(),
                -1 => "La droite est plus lourde".into(),
                _ => "Équilibre".into(),
            };
        }
        if dans(s.x, s.y, 160.0, 350.0, 130.0, 36.0) {
            self.devine = !self.devine;
        }
        if !self.lourde_connue && dans(s.x, s.y, 300.0, 350.0, 150.0, 36.0) {
            self.choix_lourd = !self.choix_lourd;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 240, 228));
        let r = self.historique.last().map(|h| h.2).unwrap_or(0) as f32;
        let a = -r * 0.18;
        let (cx, cy) = (320.0, 110.0);
        t.rect(cx - 4.0, cy, 8.0, 120.0, rgb(120, 90, 60));
        t.rect(cx - 50.0, 228.0, 100.0, 10.0, rgb(120, 90, 60));
        let (gx, gy) = (cx - a.cos() * 170.0, cy - a.sin() * 170.0);
        let (dx, dy) = (cx + a.cos() * 170.0, cy + a.sin() * 170.0);
        t.trait_(gx, gy, dx, dy, 5.0, rgb(150, 110, 70));
        for (x, y, cote) in [(gx, gy, 1u8), (dx, dy, 2u8)] {
            t.trait_(x, y, x - 45.0, y + 60.0, 1.5, gris(100));
            t.trait_(x, y, x + 45.0, y + 60.0, 1.5, gris(100));
            t.rect_rond(x - 60.0, y + 60.0, 120.0, 10.0, 5.0, rgb(190, 160, 90));
            let dessus: Vec<usize> = (0..self.n).filter(|&i| self.place[i] == cote).collect();
            for (k, &i) in dessus.iter().enumerate() {
                let px = x - 50.0 + (k % 6) as f32 * 20.0;
                let py = y + 50.0 - (k / 6) as f32 * 18.0;
                t.rond(px, py, 9.0, rgb(230, 190, 60));
                t.texte(px, py, &(i + 1).to_string(), 9.0, gris(30));
            }
        }
        for i in 0..self.n {
            let (x, y) = Self::piece(i);
            let c = match self.place[i] {
                1 => rgb(120, 170, 240),
                2 => rgb(240, 150, 120),
                _ => rgb(230, 190, 60),
            };
            t.rond(x, y, 19.0, c);
            t.cercle(x, y, 19.0, 2.0, rgb(160, 120, 30));
            t.texte(x, y, &(i + 1).to_string(), 14.0, gris(30));
        }
        t.texte(320.0, 330.0, "Bleu = plateau gauche, orange = plateau droit", 11.0, gris(110));
        t.rect_rond(20.0, 350.0, 130.0, 36.0, 8.0, rgb(60, 150, 90));
        t.texte(85.0, 368.0, &format!("⚖ Peser ({}/{})", self.historique.len(), self.pesees_max), 14.0, Color32::WHITE);
        t.rect_rond(160.0, 350.0, 130.0, 36.0, 8.0, if self.devine { rgb(250, 150, 40) } else { rgb(90, 100, 140) });
        t.texte(225.0, 368.0, if self.devine { "Clique la pièce !" } else { "🎯 Je sais" }, 14.0, Color32::WHITE);
        if !self.lourde_connue {
            t.rect_rond(300.0, 350.0, 150.0, 36.0, 8.0, rgb(90, 100, 140));
            t.texte(375.0, 368.0, if self.choix_lourd { "Elle est plus lourde" } else { "Elle est plus légère" }, 13.0, Color32::WHITE);
        }
        t.texte(320.0, 20.0, &self.message, 15.0, gris(40));
        for (k, (g, d, r)) in self.historique.iter().enumerate() {
            let f = |v: &Vec<usize>| v.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(",");
            let signe = match r {
                1 => ">",
                -1 => "<",
                _ => "=",
            };
            t.texte_g(470.0, 50.0 + k as f32 * 20.0, &format!("{} {} {}", f(g), signe, f(d)), 12.0, gris(60));
        }
        if let Some(ok) = self.resultat {
            let sens = if self.plus_lourde { "plus lourde" } else { "plus légère" };
            bravo(t, &if ok { format!("Oui ! La pièce {} était {sens}. Clique pour la suite", self.fausse + 1) } else { format!("Non, c'était la pièce {} ({sens}). Clique pour réessayer", self.fausse + 1) });
        }
    }
    fn score(&self) -> i64 {
        self.trouvees
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Guerre des fourmis ----------------

struct Fourmi {
    x: f32,
    y: f32,
    camp: usize,
    soldat: bool,
    pv: f32,
    charge: bool,
}

pub struct Fourmis {
    fourmis: Vec<Fourmi>,
    nids: [(f32, f32, f32); 2],
    reserve: [f32; 2],
    miettes: Vec<(f32, f32, u32)>,
    ralliement: [(f32, f32); 2],
    ramasse: i64,
    fin: Option<bool>,
    temps: f32,
}

impl Fourmis {
    pub fn new() -> Self {
        let mut f = Fourmis { fourmis: vec![], nids: [(70.0, 180.0, 100.0), (570.0, 180.0, 100.0)], reserve: [10.0, 10.0], miettes: vec![], ralliement: [(160.0, 180.0), (480.0, 180.0)], ramasse: 0, fin: None, temps: 0.0 };
        for c in 0..2 {
            for _ in 0..3 {
                f.naitre(c, false);
            }
        }
        for _ in 0..8 {
            f.miettes.push((entre(120.0, 520.0), entre(40.0, 330.0), 6 + de(10) as u32));
        }
        f
    }
    fn naitre(&mut self, camp: usize, soldat: bool) {
        let (x, y, _) = self.nids[camp];
        self.fourmis.push(Fourmi { x: x + entre(-10.0, 10.0), y: y + entre(-10.0, 10.0), camp, soldat, pv: if soldat { 30.0 } else { 10.0 }, charge: false });
    }
}

impl Jeu for Fourmis {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin.is_some() {
            return;
        }
        self.temps += dt;
        if e.clic {
            if let Some(s) = e.souris {
                if dans(s.x, s.y, 10.0, 362.0, 150.0, 32.0) {
                    if self.reserve[0] >= 5.0 {
                        self.reserve[0] -= 5.0;
                        self.naitre(0, false);
                    }
                } else if dans(s.x, s.y, 170.0, 362.0, 150.0, 32.0) {
                    if self.reserve[0] >= 12.0 {
                        self.reserve[0] -= 12.0;
                        self.naitre(0, true);
                    }
                } else if s.y < 355.0 {
                    self.ralliement[0] = (s.x, s.y);
                }
            }
        }
        // l'ordi
        let ouvrieres = self.fourmis.iter().filter(|f| f.camp == 1 && !f.soldat).count();
        let soldats = self.fourmis.iter().filter(|f| f.camp == 1 && f.soldat).count();
        if ouvrieres < 6 && self.reserve[1] >= 5.0 {
            self.reserve[1] -= 5.0;
            self.naitre(1, false);
        } else if self.reserve[1] >= 12.0 {
            self.reserve[1] -= 12.0;
            self.naitre(1, true);
        }
        self.ralliement[1] = if soldats >= 7 { (self.nids[0].0, self.nids[0].1) } else { (480.0, 180.0) };
        if rnd() < dt * 0.3 && self.miettes.len() < 12 {
            self.miettes.push((entre(120.0, 520.0), entre(40.0, 330.0), 6 + de(10) as u32));
        }
        // déplacements et combats
        let n = self.fourmis.len();
        for i in 0..n {
            let (fx, fy, camp, soldat) = (self.fourmis[i].x, self.fourmis[i].y, self.fourmis[i].camp, self.fourmis[i].soldat);
            let (cible, vitesse) = if soldat {
                let ennemi = (0..n).filter(|&j| self.fourmis[j].camp != camp && self.fourmis[j].pv > 0.0).map(|j| (j, dist((fx, fy), (self.fourmis[j].x, self.fourmis[j].y)))).filter(|x| x.1 < 70.0).min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((j, d)) = ennemi {
                    if d < 10.0 {
                        self.fourmis[j].pv -= 12.0 * dt;
                    }
                    ((self.fourmis[j].x, self.fourmis[j].y), 55.0)
                } else {
                    let (nx, ny, _) = self.nids[1 - camp];
                    if dist((fx, fy), (nx, ny)) < 28.0 {
                        self.nids[1 - camp].2 -= 3.0 * dt;
                    }
                    (self.ralliement[camp], 50.0)
                }
            } else if self.fourmis[i].charge {
                let (nx, ny, _) = self.nids[camp];
                if dist((fx, fy), (nx, ny)) < 14.0 {
                    self.fourmis[i].charge = false;
                    self.reserve[camp] += 1.0;
                    if camp == 0 {
                        self.ramasse += 1;
                    }
                }
                ((nx, ny), 45.0)
            } else {
                let m = self.miettes.iter().enumerate().min_by(|a, b| dist((fx, fy), (a.1 .0, a.1 .1)).total_cmp(&dist((fx, fy), (b.1 .0, b.1 .1))));
                match m {
                    Some((k, &(mx, my, _))) => {
                        if dist((fx, fy), (mx, my)) < 8.0 {
                            self.fourmis[i].charge = true;
                            self.miettes[k].2 -= 1;
                        }
                        ((mx, my), 45.0)
                    }
                    None => ((self.nids[camp].0, self.nids[camp].1), 30.0),
                }
            };
            let (dx, dy) = (cible.0 - fx, cible.1 - fy);
            let d = (dx * dx + dy * dy).sqrt().max(0.01);
            let pas = (vitesse * dt).min(d);
            self.fourmis[i].x += dx / d * pas + entre(-0.6, 0.6);
            self.fourmis[i].y += dy / d * pas + entre(-0.6, 0.6);
        }
        self.miettes.retain(|m| m.2 > 0);
        self.fourmis.retain(|f| f.pv > 0.0);
        if self.nids[1].2 <= 0.0 {
            self.fin = Some(true);
        } else if self.nids[0].2 <= 0.0 {
            self.fin = Some(false);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 120, 80));
        for &(x, y, n) in &self.miettes {
            for k in 0..n.min(8) {
                t.rond(x + (k % 3) as f32 * 4.0 - 4.0, y + (k / 3) as f32 * 4.0 - 4.0, 2.5, rgb(240, 230, 190));
            }
        }
        for (c, &(x, y, pv)) in self.nids.iter().enumerate() {
            let col = if c == 0 { rgb(60, 50, 40) } else { rgb(120, 40, 30) };
            t.rond(x, y, 26.0, col);
            t.rond(x, y, 8.0, gris(20));
            t.jauge(x - 30.0, y - 40.0, 60.0, 6.0, pv / 100.0, if c == 0 { rgb(80, 200, 100) } else { rgb(230, 80, 60) });
        }
        let (rx, ry) = self.ralliement[0];
        t.texte(rx, ry, "🚩", 16.0, Color32::WHITE);
        for f in &self.fourmis {
            let c = if f.camp == 0 { gris(25) } else { rgb(180, 40, 30) };
            let r = if f.soldat { 4.5 } else { 3.0 };
            t.rond(f.x, f.y, r, c);
            t.rond(f.x + r, f.y, r * 0.7, c);
            if f.charge {
                t.rond(f.x + r * 2.0, f.y, 2.0, rgb(240, 230, 190));
            }
        }
        t.rect(0.0, 356.0, L, 44.0, Color32::from_black_alpha(120));
        t.rect_rond(10.0, 362.0, 150.0, 32.0, 6.0, rgb(90, 80, 60));
        t.texte(85.0, 378.0, "🐜 Ouvrière (5)", 13.0, Color32::WHITE);
        t.rect_rond(170.0, 362.0, 150.0, 32.0, 6.0, rgb(90, 80, 60));
        t.texte(245.0, 378.0, "⚔ Soldat (12)", 13.0, Color32::WHITE);
        t.texte(470.0, 378.0, &format!("Réserve : {:.0} miettes", self.reserve[0]), 14.0, rgb(250, 240, 200));
        if let Some(g) = self.fin {
            bravo(t, if g { "La fourmilière rouge est détruite ! Tu gagnes (R pour rejouer)" } else { "Ta fourmilière est tombée… (R pour rejouer)" });
        }
    }
    fn score(&self) -> i64 {
        self.ramasse + if self.fin == Some(true) { 100 } else { 0 }
    }
    fn fini(&self) -> bool {
        self.fin.is_some()
    }
}

// ---------------- Échecs à 4 ----------------

const E4: usize = 14;
/// Pièce : 0 pion, 1 cavalier, 2 fou, 3 tour, 4 dame, 5 roi.
type P4 = Option<(u8, u8)>;

const COUL4: [Color32; 4] = [Color32::from_rgb(220, 50, 50), Color32::from_rgb(50, 100, 230), Color32::from_rgb(230, 180, 20), Color32::from_rgb(40, 160, 70)];
const VALEUR: [i32; 6] = [1, 3, 3, 5, 9, 50];

pub struct Echecs4 {
    g: [[P4; E4]; E4],
    trait_: u8,
    vivants: [bool; 4],
    choisi: Option<(usize, usize)>,
    minuterie: f32,
    victoires: i64,
    fin: Option<bool>,
    dernier: Option<((usize, usize), (usize, usize))>,
}

fn case_valide(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < E4 as i32 && y < E4 as i32 && !((x < 3 || x > 10) && (y < 3 || y > 10))
}

/// Direction « en avant » des pions de chaque joueur.
const AVANT: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

impl Echecs4 {
    pub fn new() -> Self {
        let mut g = [[None; E4]; E4];
        let rang = [3u8, 1, 2, 4, 5, 2, 1, 3];
        for i in 0..8 {
            let k = 3 + i;
            g[13][k] = Some((0, rang[i]));
            g[12][k] = Some((0, 0));
            g[k][0] = Some((1, rang[7 - i]));
            g[k][1] = Some((1, 0));
            g[0][k] = Some((2, rang[7 - i]));
            g[1][k] = Some((2, 0));
            g[k][13] = Some((3, rang[i]));
            g[k][12] = Some((3, 0));
        }
        Echecs4 { g, trait_: 0, vivants: [true; 4], choisi: None, minuterie: 0.0, victoires: 0, fin: None, dernier: None }
    }
    fn coups(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let Some((j, p)) = self.g[y][x] else { return vec![] };
        let mut v = vec![];
        let libre = |a: i32, b: i32| case_valide(a, b) && self.g[b as usize][a as usize].is_none();
        let ennemi = |a: i32, b: i32| case_valide(a, b) && self.g[b as usize][a as usize].is_some_and(|q| q.0 != j);
        let (xi, yi) = (x as i32, y as i32);
        match p {
            0 => {
                let (dx, dy) = AVANT[j as usize];
                if libre(xi + dx, yi + dy) {
                    v.push((xi + dx, yi + dy));
                    let depart = match j {
                        0 => yi == 12,
                        1 => xi == 1,
                        2 => yi == 1,
                        _ => xi == 12,
                    };
                    if depart && libre(xi + 2 * dx, yi + 2 * dy) {
                        v.push((xi + 2 * dx, yi + 2 * dy));
                    }
                }
                let cotes = if dx == 0 { [(1, dy), (-1, dy)] } else { [(dx, 1), (dx, -1)] };
                for (a, b) in cotes {
                    if ennemi(xi + a, yi + b) {
                        v.push((xi + a, yi + b));
                    }
                }
            }
            1 | 5 => {
                let sauts: &[(i32, i32)] = if p == 1 { &[(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)] } else { &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] };
                for &(a, b) in sauts {
                    if libre(xi + a, yi + b) || ennemi(xi + a, yi + b) {
                        v.push((xi + a, yi + b));
                    }
                }
            }
            _ => {
                let dirs: &[(i32, i32)] = match p {
                    2 => &[(1, 1), (1, -1), (-1, 1), (-1, -1)],
                    3 => &[(1, 0), (-1, 0), (0, 1), (0, -1)],
                    _ => &[(1, 1), (1, -1), (-1, 1), (-1, -1), (1, 0), (-1, 0), (0, 1), (0, -1)],
                };
                for &(a, b) in dirs {
                    let (mut cx, mut cy) = (xi + a, yi + b);
                    while libre(cx, cy) {
                        v.push((cx, cy));
                        cx += a;
                        cy += b;
                    }
                    if ennemi(cx, cy) {
                        v.push((cx, cy));
                    }
                }
            }
        }
        v.into_iter().map(|(a, b)| (a as usize, b as usize)).collect()
    }
    fn attaquee(&self, x: usize, y: usize, par_autre_que: u8) -> bool {
        for yy in 0..E4 {
            for xx in 0..E4 {
                if let Some((j, _)) = self.g[yy][xx] {
                    if j != par_autre_que && self.vivants[j as usize] && self.coups(xx, yy).contains(&(x, y)) {
                        return true;
                    }
                }
            }
        }
        false
    }
    fn jouer(&mut self, de_: (usize, usize), a: (usize, usize)) {
        let (j, mut p) = self.g[de_.1][de_.0].unwrap();
        if let Some((k, 5)) = self.g[a.1][a.0] {
            // roi pris : ce joueur est éliminé
            self.vivants[k as usize] = false;
            for l in &mut self.g {
                for c in l.iter_mut() {
                    if c.is_some_and(|q| q.0 == k) {
                        *c = None;
                    }
                }
            }
        }
        if p == 0 {
            let avance = match j {
                0 => 12 - a.1 as i32,
                1 => a.0 as i32 - 1,
                2 => a.1 as i32 - 1,
                _ => 12 - a.0 as i32,
            };
            if avance >= 6 {
                p = 4;
            }
        }
        self.g[de_.1][de_.0] = None;
        self.g[a.1][a.0] = Some((j, p));
        self.dernier = Some((de_, a));
        if !self.vivants[0] {
            self.fin = Some(false);
        } else if self.vivants.iter().filter(|v| **v).count() == 1 {
            self.fin = Some(true);
            self.victoires += 1;
        }
        loop {
            self.trait_ = (self.trait_ + 1) % 4;
            if self.vivants[self.trait_ as usize] {
                break;
            }
        }
    }
    fn coup_ordi(&mut self) {
        let j = self.trait_;
        let mut mieux: Option<(i32, (usize, usize), (usize, usize))> = None;
        for y in 0..E4 {
            for x in 0..E4 {
                if self.g[y][x].is_some_and(|q| q.0 == j) {
                    let p = self.g[y][x].unwrap().1;
                    for a in self.coups(x, y) {
                        let gain = self.g[a.1][a.0].map(|q| VALEUR[q.1 as usize] * 10).unwrap_or(0);
                        let mut copie = Echecs4 { g: self.g, ..Echecs4::new() };
                        copie.vivants = self.vivants;
                        copie.g[a.1][a.0] = Some((j, p));
                        copie.g[y][x] = None;
                        let risque = if copie.attaquee(a.0, a.1, j) { VALEUR[p as usize] * 8 } else { 0 };
                        let n = gain - risque + de(6) as i32;
                        if mieux.is_none_or(|m| n > m.0) {
                            mieux = Some((n, (x, y), a));
                        }
                    }
                }
            }
        }
        match mieux {
            Some((_, d, a)) => self.jouer(d, a),
            None => {
                // bloqué : passe son tour
                loop {
                    self.trait_ = (self.trait_ + 1) % 4;
                    if self.vivants[self.trait_ as usize] {
                        break;
                    }
                }
            }
        }
    }
}

impl Jeu for Echecs4 {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin.is_some() {
            if e.clic {
                let v = self.victoires;
                *self = Echecs4 { victoires: v, ..Echecs4::new() };
            }
            return;
        }
        if self.trait_ != 0 {
            self.minuterie -= dt;
            if self.minuterie <= 0.0 {
                self.minuterie = 0.45;
                self.coup_ordi();
            }
            return;
        }
        if !e.clic {
            return;
        }
        let (ox, oy, c) = cadre(E4, E4, 10.0, 8.0, 384.0, 384.0);
        let Some((x, y)) = case_sous(e, ox, oy, c, E4, E4) else { return };
        if let Some(d) = self.choisi {
            if self.coups(d.0, d.1).contains(&(x, y)) {
                self.jouer(d, (x, y));
                self.choisi = None;
                self.minuterie = 0.45;
                return;
            }
        }
        self.choisi = if self.g[y][x].is_some_and(|q| q.0 == 0) { Some((x, y)) } else { None };
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 40, 48));
        let (ox, oy, c) = cadre(E4, E4, 10.0, 8.0, 384.0, 384.0);
        let possibles = self.choisi.map(|d| self.coups(d.0, d.1)).unwrap_or_default();
        for y in 0..E4 {
            for x in 0..E4 {
                if !case_valide(x as i32, y as i32) {
                    continue;
                }
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                let mut col = if (x + y) % 2 == 0 { rgb(238, 220, 190) } else { rgb(180, 140, 100) };
                if self.dernier.is_some_and(|(a, b)| a == (x, y) || b == (x, y)) {
                    col = rgb(220, 210, 120);
                }
                if self.choisi == Some((x, y)) {
                    col = rgb(250, 200, 80);
                }
                t.rect(px, py, c, c, col);
                if possibles.contains(&(x, y)) {
                    t.rond(px + c / 2.0, py + c / 2.0, c * 0.15, Color32::from_black_alpha(90));
                }
                if let Some((j, p)) = self.g[y][x] {
                    t.texte(px + c / 2.0, py + c / 2.0 + 1.0, &['♟', '♞', '♝', '♜', '♛', '♚'][p as usize].to_string(), c * 0.85, COUL4[j as usize]);
                }
            }
        }
        let noms = ["Toi (rouge)", "Bleu", "Jaune", "Vert"];
        for k in 0..4 {
            let y = 40.0 + k as f32 * 30.0;
            t.rond(430.0, y, 8.0, COUL4[k]);
            let etat = if !self.vivants[k] { " — éliminé" } else if self.trait_ as usize == k { " ◀ joue" } else { "" };
            t.texte_g(445.0, y, &format!("{}{}", noms[k], etat), 14.0, if self.vivants[k] { Color32::WHITE } else { gris(120) });
        }
        t.texte_g(415.0, 180.0, "Prends les rois adverses.", 12.0, gris(190));
        t.texte_g(415.0, 198.0, "Les pions deviennent dame", 12.0, gris(190));
        t.texte_g(415.0, 214.0, "au milieu du plateau.", 12.0, gris(190));
        if let Some(g) = self.fin {
            bravo(t, if g { "Tu es le dernier roi debout ! Clique pour rejouer" } else { "Ton roi est tombé. Clique pour rejouer" });
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Pièces à retourner ----------------

pub struct Pieces {
    p: Vec<bool>,
    k: usize,
    coups: u32,
    mini: u32,
    niveau: u32,
    gagne: bool,
}

impl Pieces {
    pub fn new() -> Self {
        let mut p = Pieces { p: vec![], k: 3, coups: 0, mini: 0, niveau: 1, gagne: false };
        p.generer();
        p
    }
    fn generer(&mut self) {
        let n = (7 + self.niveau as usize).min(14);
        self.k = 2 + (self.niveau as usize % 3);
        self.p = vec![true; n];
        while self.p.iter().all(|x| *x) {
            for _ in 0..(2 + self.niveau as usize).min(9) {
                let i = de(n - self.k + 1);
                for j in i..i + self.k {
                    self.p[j] = !self.p[j];
                }
            }
        }
        // minimum : de gauche à droite, on retourne dès qu'on voit une face
        let mut q = self.p.clone();
        self.mini = 0;
        for i in 0..=n - self.k {
            if !q[i] {
                for j in i..i + self.k {
                    q[j] = !q[j];
                }
                self.mini += 1;
            }
        }
        self.coups = 0;
        self.gagne = false;
    }
    fn place(&self, i: usize) -> f32 {
        let n = self.p.len() as f32;
        L / 2.0 + (i as f32 - (n - 1.0) / 2.0) * 44.0
    }
}

impl Jeu for Pieces {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.niveau += 1;
            self.generer();
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 250.0, 330.0, 140.0, 34.0) {
            self.niveau = self.niveau.max(1);
            self.generer();
            return;
        }
        for i in 0..self.p.len() {
            if dist((s.x, s.y), (self.place(i), 200.0)) < 20.0 {
                let debut = i.min(self.p.len() - self.k);
                for j in debut..debut + self.k {
                    self.p[j] = !self.p[j];
                }
                self.coups += 1;
                if self.p.iter().all(|x| *x) {
                    self.gagne = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 60, 80));
        for (i, &pile) in self.p.iter().enumerate() {
            let x = self.place(i);
            t.rond(x, 200.0, 20.0, if pile { rgb(240, 200, 60) } else { rgb(170, 170, 180) });
            t.cercle(x, 200.0, 20.0, 2.0, if pile { rgb(180, 140, 30) } else { gris(110) });
            t.texte(x, 200.0, if pile { "P" } else { "F" }, 16.0, gris(40));
        }
        t.texte(320.0, 60.0, &format!("Chaque clic retourne {} pièces côte à côte", self.k), 18.0, Color32::WHITE);
        t.texte(320.0, 90.0, &format!("Niveau {} · {} coups (on peut en {})", self.niveau, self.coups, self.mini), 14.0, gris(200));
        t.rect_rond(250.0, 330.0, 140.0, 34.0, 8.0, rgb(200, 120, 60));
        t.texte(320.0, 347.0, "⏭ Autre partie", 14.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Toutes côté pile ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Rails hexagonaux ----------------

const HEXD: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];
const RAYON: i32 = 3;

pub struct Rails {
    cases: Vec<(i32, i32)>,
    rails: Vec<(u8, u8)>,
    depart: usize,
    arrivee: usize,
    train: Option<(Vec<usize>, f32, bool)>,
    niveau: u32,
    gagne: bool,
}

impl Rails {
    pub fn new() -> Self {
        let mut r = Rails { cases: vec![], rails: vec![], depart: 0, arrivee: 0, train: None, niveau: 1, gagne: false };
        r.generer();
        r
    }
    fn indice(&self, c: (i32, i32)) -> Option<usize> {
        self.cases.iter().position(|&x| x == c)
    }
    fn generer(&mut self) {
        let mut cases = vec![];
        for q in -RAYON..=RAYON {
            for r in -RAYON..=RAYON {
                if (q + r).abs() <= RAYON {
                    cases.push((q, r));
                }
            }
        }
        self.cases = cases;
        let n = self.cases.len();
        let dep = (-RAYON, de(RAYON as usize + 1) as i32);
        let arr = (RAYON, -(de(RAYON as usize + 1) as i32));
        // chemin au hasard de la gare verte (entrée par l'ouest) à la rouge (sortie par l'est)
        let mut chemin;
        loop {
            chemin = vec![dep];
            let mut ok = false;
            for _ in 0..60 {
                let c = *chemin.last().unwrap();
                if c == arr {
                    ok = true;
                    break;
                }
                let mut v: Vec<(i32, i32)> = HEXD.iter().map(|d| (c.0 + d.0, c.1 + d.1)).filter(|p| self.indice(*p).is_some() && !chemin.contains(p)).collect();
                if v.is_empty() {
                    break;
                }
                // un peu attiré vers l'arrivée
                if rnd() < 0.5 {
                    v.sort_by_key(|p| (p.0 - arr.0).abs() + (p.1 - arr.1).abs() + (p.0 + p.1 - arr.0 - arr.1).abs());
                    chemin.push(v[0]);
                } else {
                    chemin.push(v[de(v.len())]);
                }
            }
            if ok && chemin.len() >= 6 + self.niveau.min(6) as usize {
                break;
            }
        }
        let mut rails: Vec<(u8, u8)> = (0..n).map(|_| {
            let a = de(6) as u8;
            (a, (a + 2 + de(3) as u8) % 6)
        }).collect();
        for (k, &c) in chemin.iter().enumerate() {
            let entree = if k == 0 { 3 } else {
                let p = chemin[k - 1];
                HEXD.iter().position(|d| (c.0 + d.0, c.1 + d.1) == p).unwrap() as u8
            };
            let sortie = if k + 1 == chemin.len() { 0 } else {
                let s = chemin[k + 1];
                HEXD.iter().position(|d| (c.0 + d.0, c.1 + d.1) == s).unwrap() as u8
            };
            rails[self.indice(c).unwrap()] = (entree, sortie);
        }
        // on tourne tout au hasard
        for r in rails.iter_mut() {
            let k = de(6) as u8;
            *r = ((r.0 + k) % 6, (r.1 + k) % 6);
        }
        self.rails = rails;
        self.depart = self.indice(dep).unwrap();
        self.arrivee = self.indice(arr).unwrap();
        self.train = None;
        self.gagne = false;
    }
    fn centre(&self, i: usize) -> (f32, f32) {
        let (q, r) = self.cases[i];
        let s = 30.0;
        (300.0 + s * 1.732 * (q as f32 + r as f32 / 2.0), 195.0 + s * 1.5 * r as f32)
    }
    fn bord(&self, i: usize, cote: u8) -> (f32, f32) {
        let (x, y) = self.centre(i);
        let a = -(cote as f32) * std::f32::consts::PI / 3.0;
        (x + a.cos() * 26.0, y + a.sin() * 26.0)
    }
    fn parcours(&self) -> (Vec<usize>, bool) {
        let mut v = vec![];
        let mut i = self.depart;
        let mut entree = 3u8;
        loop {
            let (a, b) = self.rails[i];
            let sortie = if a == entree { b } else if b == entree { a } else { return (v, false) };
            v.push(i);
            if i == self.arrivee && sortie == 0 {
                return (v, true);
            }
            let c = self.cases[i];
            let d = HEXD[sortie as usize];
            match self.indice((c.0 + d.0, c.1 + d.1)) {
                Some(n) if !v.contains(&n) => {
                    i = n;
                    entree = (sortie + 3) % 6;
                }
                _ => return (v, false),
            }
        }
    }
}

impl Jeu for Rails {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.niveau += 1;
                self.generer();
            }
            return;
        }
        if let Some((ref ch, ref mut p, ok)) = self.train {
            *p += dt * 3.0;
            if *p >= ch.len() as f32 + 0.3 {
                if ok {
                    self.gagne = true;
                }
                self.train = None;
            }
            return;
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 500.0, 350.0, 130.0, 38.0) {
            let (ch, ok) = self.parcours();
            self.train = Some((ch, 0.0, ok));
            return;
        }
        if let Some(i) = (0..self.cases.len()).find(|&i| dist((s.x, s.y), self.centre(i)) < 26.0) {
            let (a, b) = self.rails[i];
            self.rails[i] = ((a + 1) % 6, (b + 1) % 6);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(110, 160, 90));
        for i in 0..self.cases.len() {
            let (x, y) = self.centre(i);
            let pts: Vec<(f32, f32)> = (0..6).map(|k| {
                let a = std::f32::consts::PI / 3.0 * k as f32 + std::f32::consts::PI / 6.0;
                (x + a.cos() * 29.0, y + a.sin() * 29.0)
            }).collect();
            t.poly(&pts, rgb(200, 180, 130));
            t.boucle(&pts, 1.0, rgb(150, 130, 90));
            let (a, b) = self.rails[i];
            let (p, q) = (self.bord(i, a), self.bord(i, b));
            let courbe: Vec<(f32, f32)> = (0..=10).map(|k| {
                let u = k as f32 / 10.0;
                let (m1, m2) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u));
                (m1 * p.0 + m2 * x + u * u * q.0, m1 * p.1 + m2 * y + u * u * q.1)
            }).collect();
            t.ligne(&courbe, 7.0, rgb(110, 80, 50));
            t.ligne(&courbe, 2.0, gris(200));
        }
        for (i, c, n) in [(self.depart, rgb(60, 200, 80), 3u8), (self.arrivee, rgb(230, 60, 60), 0u8)] {
            let (x, y) = self.bord(i, n);
            let (dx, _) = (x - self.centre(i).0, 0.0);
            t.rect_rond(x + dx.signum() * 6.0 - 14.0, y - 12.0, 28.0, 24.0, 5.0, c);
        }
        if let Some((ref ch, p, _)) = self.train {
            let k = (p as usize).min(ch.len().saturating_sub(1));
            if let Some(&i) = ch.get(k) {
                let (x, y) = self.centre(i);
                t.rect_rond(x - 10.0, y - 8.0, 20.0, 16.0, 4.0, rgb(40, 60, 160));
                t.rond(x, y - 12.0, 4.0, gris(220));
            }
        }
        t.rect_rond(500.0, 350.0, 130.0, 38.0, 8.0, rgb(60, 80, 160));
        t.texte(565.0, 369.0, "🚂 Départ !", 15.0, Color32::WHITE);
        t.texte_g(10.0, 14.0, &format!("Niveau {}", self.niveau), 15.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Le train est bien arrivé ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Le compte du jour ----------------

/// Résultats du jour : jour -> liste (prénom, secondes).
type Classement = HashMap<String, Vec<(String, f32)>>;

pub struct CompteDuJour {
    jour: i64,
    plaques: Vec<i64>,
    cible: i64,
    v: Vec<Option<i64>>,
    choisi: Option<usize>,
    op: Option<u8>,
    nom: String,
    joue: bool,
    temps: f32,
    gagne: bool,
    classement: Classement,
}

fn graine(j: i64) -> impl FnMut(usize) -> usize {
    let mut s = (j as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xC0FF_EE;
    move |n| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s % n as u64) as usize
    }
}

impl CompteDuJour {
    pub fn new() -> Self {
        let jour = crate::minijeux4::jour_local();
        let mut r = graine(jour);
        let grosses = [25, 50, 75, 100];
        let (plaques, cible) = loop {
            let mut p: Vec<i64> = (0..6).map(|k| if k < 1 + r(2) { grosses[r(4)] } else { 1 + r(10) as i64 }).collect();
            p.sort();
            // on fabrique la cible en combinant des plaques au hasard : elle est donc atteignable
            let mut pile: Vec<i64> = p.clone();
            for k in (1..pile.len()).rev() {
                pile.swap(k, r(k + 1));
            }
            let mut v = pile[0];
            for &b in &pile[1..2 + r(4)] {
                v = match r(4) {
                    0 => v + b,
                    1 if v > b => v - b,
                    2 if v * b < 1000 => v * b,
                    3 if b > 1 && v % b == 0 => v / b,
                    _ => v + b,
                };
            }
            if (101..1000).contains(&v) {
                break (p, v);
            }
        };
        CompteDuJour { jour, v: plaques.iter().map(|x| Some(*x)).collect(), plaques, cible, choisi: None, op: None, nom: String::new(), joue: false, temps: 0.0, gagne: false, classement: crate::outil::charger("casse_du_jour") }
    }
    fn du_jour(&self) -> Vec<(String, f32)> {
        let mut v = self.classement.get(&self.jour.to_string()).cloned().unwrap_or_default();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v
    }
}

impl Jeu for CompteDuJour {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.joue {
            for c in e.texte.chars() {
                if c.is_alphabetic() && self.nom.chars().count() < 14 {
                    self.nom.push(c);
                }
            }
            if e.efface {
                self.nom.pop();
            }
            if e.j2.action() && !self.nom.is_empty() {
                self.joue = true;
            }
            return;
        }
        if self.gagne {
            return;
        }
        self.temps += dt;
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 20.0, 340.0, 140.0, 34.0) {
            self.v = self.plaques.iter().map(|x| Some(*x)).collect();
            self.choisi = None;
            self.op = None;
            return;
        }
        for k in 0..4 {
            if dans(s.x, s.y, 20.0 + k as f32 * 70.0, 250.0, 60.0, 50.0) && self.choisi.is_some() {
                self.op = Some(k as u8);
                return;
            }
        }
        for i in 0..6 {
            if !dans(s.x, s.y, 20.0 + i as f32 * 62.0, 150.0, 56.0, 60.0) {
                continue;
            }
            let Some(b) = self.v[i] else { return };
            match (self.choisi, self.op) {
                (Some(j), Some(op)) if j != i => {
                    let a = self.v[j].unwrap();
                    let r = match op {
                        0 => Some(a + b),
                        1 => (a > b).then_some(a - b),
                        2 => Some(a * b),
                        _ => (b != 0 && a % b == 0).then(|| a / b),
                    };
                    if let Some(r) = r {
                        self.v[j] = None;
                        self.v[i] = Some(r);
                        self.choisi = Some(i);
                        self.op = None;
                        if r == self.cible {
                            self.gagne = true;
                            let l = self.classement.entry(self.jour.to_string()).or_default();
                            match l.iter_mut().find(|x| x.0 == self.nom) {
                                Some(x) => x.1 = x.1.min(self.temps),
                                None => l.push((self.nom.clone(), self.temps)),
                            }
                            // on garde seulement les 30 derniers jours
                            let jour = self.jour;
                            self.classement.retain(|k, _| k.parse::<i64>().map(|j| jour - j < 30).unwrap_or(false));
                            crate::outil::enregistrer("casse_du_jour", &self.classement);
                        }
                    }
                }
                _ => {
                    self.choisi = if self.choisi == Some(i) { None } else { Some(i) };
                    self.op = None;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(28, 42, 70));
        if !self.joue {
            t.texte(200.0, 120.0, "📅 Le compte du jour", 28.0, rgb(255, 220, 120));
            t.texte(200.0, 170.0, "Tape ton prénom puis Entrée", 16.0, Color32::WHITE);
            t.rect_rond(80.0, 200.0, 240.0, 44.0, 8.0, Color32::WHITE);
            t.texte(200.0, 222.0, &format!("{}▏", self.nom), 22.0, gris(30));
            t.texte(200.0, 280.0, "Le même tirage pour tout le monde aujourd'hui", 13.0, gris(200));
        } else {
            t.texte(200.0, 60.0, "Trouve :", 18.0, Color32::WHITE);
            t.rect_rond(120.0, 80.0, 160.0, 54.0, 10.0, rgb(250, 200, 60));
            t.texte(200.0, 107.0, &self.cible.to_string(), 34.0, gris(30));
            for i in 0..6 {
                let x = 20.0 + i as f32 * 62.0;
                if let Some(v) = self.v[i] {
                    t.rect_rond(x, 150.0, 56.0, 60.0, 8.0, if self.choisi == Some(i) { rgb(255, 220, 120) } else { Color32::WHITE });
                    t.texte(x + 28.0, 180.0, &v.to_string(), if v > 999 { 14.0 } else { 20.0 }, gris(30));
                }
            }
            for (k, o) in ["+", "−", "×", "÷"].iter().enumerate() {
                let x = 20.0 + k as f32 * 70.0;
                t.rect_rond(x, 250.0, 60.0, 50.0, 8.0, if self.op == Some(k as u8) { rgb(255, 160, 60) } else { rgb(70, 100, 150) });
                t.texte(x + 30.0, 275.0, o, 26.0, Color32::WHITE);
            }
            t.rect_rond(20.0, 340.0, 140.0, 34.0, 8.0, rgb(90, 100, 110));
            t.texte(90.0, 357.0, "↺ Recommencer", 14.0, Color32::WHITE);
            t.texte(260.0, 357.0, &format!("{:.0} s", self.temps), 18.0, Color32::WHITE);
        }
        t.rect_rond(410.0, 20.0, 220.0, 360.0, 10.0, Color32::from_white_alpha(20));
        t.texte(520.0, 40.0, "🏆 Classement du jour", 15.0, rgb(255, 220, 120));
        for (k, (n, s)) in self.du_jour().iter().take(14).enumerate() {
            let medaille = ["🥇", "🥈", "🥉"].get(k).copied().unwrap_or("  ");
            t.texte_g(425.0, 70.0 + k as f32 * 22.0, &format!("{medaille} {n}"), 14.0, Color32::WHITE);
            t.texte_g(570.0, 70.0 + k as f32 * 22.0, &format!("{s:.0} s"), 14.0, gris(210));
        }
        if self.gagne {
            bravo(t, &format!("Trouvé en {:.0} secondes ! Reviens demain pour un nouveau tirage", self.temps));
        }
    }
    fn score(&self) -> i64 {
        self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- L'intrus ----------------

const CATEGORIES: [(&str, &[&str]); 16] = [
    ("des fruits", &["pomme", "poire", "banane", "cerise", "fraise", "kiwi", "mangue", "prune", "abricot", "raisin"]),
    ("des légumes", &["carotte", "poireau", "navet", "radis", "chou", "courgette", "épinard", "haricot", "céleri", "oignon"]),
    ("des animaux de la ferme", &["vache", "cochon", "mouton", "chèvre", "poule", "canard", "lapin", "âne", "dindon", "oie"]),
    ("des animaux sauvages", &["lion", "tigre", "girafe", "zèbre", "éléphant", "loup", "renard", "ours", "gorille", "panthère"]),
    ("des couleurs", &["rouge", "vert", "bleu", "jaune", "violet", "orange", "rose", "gris", "marron", "turquoise"]),
    ("des pays", &["France", "Espagne", "Italie", "Japon", "Brésil", "Canada", "Maroc", "Chine", "Inde", "Suède"]),
    ("des instruments", &["piano", "guitare", "violon", "flûte", "trompette", "batterie", "harpe", "saxophone", "accordéon", "tambour"]),
    ("des métiers", &["boulanger", "médecin", "pompier", "facteur", "plombier", "infirmier", "pilote", "fermier", "coiffeur", "maçon"]),
    ("des outils", &["marteau", "tournevis", "scie", "pince", "clé", "perceuse", "râteau", "pelle", "lime", "niveau"]),
    ("des planètes", &["Mercure", "Vénus", "Terre", "Mars", "Jupiter", "Saturne", "Uranus", "Neptune"]),
    ("des meubles", &["table", "chaise", "armoire", "lit", "canapé", "commode", "étagère", "bureau", "buffet", "tabouret"]),
    ("des vêtements", &["pantalon", "chemise", "pull", "jupe", "manteau", "écharpe", "chaussette", "robe", "veste", "short"]),
    ("des sports", &["football", "tennis", "judo", "rugby", "natation", "ski", "basket", "escrime", "boxe", "golf"]),
    ("des oiseaux", &["moineau", "merle", "pigeon", "aigle", "hibou", "mouette", "corbeau", "perroquet", "cygne", "pie"]),
    ("des capitales", &["Paris", "Rome", "Madrid", "Londres", "Berlin", "Tokyo", "Lisbonne", "Moscou", "Ottawa", "Dakar"]),
    ("des moyens de transport", &["voiture", "vélo", "train", "avion", "bateau", "bus", "métro", "tramway", "moto", "hélicoptère"]),
];

pub struct Intrus {
    mots: Vec<String>,
    bon: usize,
    explication: String,
    temps: f32,
    score: i64,
    retour: Option<(bool, f32)>,
}

impl Intrus {
    pub fn new() -> Self {
        let mut i = Intrus { mots: vec![], bon: 0, explication: String::new(), temps: 60.0, score: 0, retour: None };
        i.generer();
        i
    }
    fn generer(&mut self) {
        if rnd() < 0.25 {
            // nombres : tous multiples de k sauf un
            let k = 2 + de(8) as i64;
            let mut v: Vec<i64> = vec![];
            while v.len() < 4 {
                let n = k * (2 + de(12) as i64);
                if !v.contains(&n) {
                    v.push(n);
                }
            }
            let mut intrus = k * (2 + de(12) as i64) + 1 + de(k as usize - 1) as i64;
            if intrus % k == 0 {
                intrus += 1;
            }
            self.bon = de(5);
            v.insert(self.bon, intrus);
            self.mots = v.iter().map(|n| n.to_string()).collect();
            self.explication = format!("les autres sont dans la table de {k}");
            return;
        }
        let a = de(CATEGORIES.len());
        let mut b = de(CATEGORIES.len());
        while b == a {
            b = de(CATEGORIES.len());
        }
        let mut liste: Vec<&str> = CATEGORIES[a].1.to_vec();
        melanger(&mut liste);
        let mut mots: Vec<String> = liste[..4].iter().map(|s| s.to_string()).collect();
        let intrus = CATEGORIES[b].1[de(CATEGORIES[b].1.len())];
        self.bon = de(5);
        mots.insert(self.bon, intrus.to_string());
        self.mots = mots;
        self.explication = format!("les autres sont {}", CATEGORIES[a].0);
    }
}

impl Jeu for Intrus {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        if let Some((_, ref mut t)) = self.retour {
            *t -= dt;
            if *t <= 0.0 {
                self.retour = None;
                self.generer();
            }
            return;
        }
        if !e.clic || self.temps <= 0.0 {
            return;
        }
        let Some(s) = e.souris else { return };
        for i in 0..self.mots.len() {
            if dans(s.x, s.y, 170.0, 80.0 + i as f32 * 56.0, 300.0, 46.0) {
                let ok = i == self.bon;
                if ok {
                    self.score += 1;
                } else {
                    self.temps -= 3.0;
                }
                self.retour = Some((ok, if ok { 0.5 } else { 1.6 }));
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 40, 90));
        t.texte(320.0, 40.0, "Clique l'intrus", 22.0, rgb(255, 220, 140));
        for (i, m) in self.mots.iter().enumerate() {
            let y = 80.0 + i as f32 * 56.0;
            let c = match self.retour {
                Some(_) if i == self.bon => rgb(90, 200, 110),
                _ => rgb(240, 236, 250),
            };
            t.rect_rond(170.0, y, 300.0, 46.0, 10.0, c);
            t.texte(320.0, y + 23.0, m, 20.0, gris(30));
        }
        if let Some((ok, _)) = self.retour {
            t.texte(320.0, 375.0, &format!("{} : {}", if ok { "Bravo" } else { "Raté" }, self.explication), 15.0, Color32::WHITE);
        }
        t.jauge(20.0, 14.0, 120.0, 10.0, self.temps / 60.0, rgb(250, 200, 80));
        t.texte(590.0, 20.0, &format!("{} trouvés", self.score), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Suites logiques ----------------

pub struct Suites {
    termes: Vec<i64>,
    reponse: i64,
    regle: String,
    saisie: String,
    vies: u32,
    score: i64,
    retour: Option<(bool, f32)>,
}

impl Suites {
    pub fn new() -> Self {
        let mut s = Suites { termes: vec![], reponse: 0, regle: String::new(), saisie: String::new(), vies: 3, score: 0, retour: None };
        s.generer();
        s
    }
    fn generer(&mut self) {
        let difficulte = (self.score / 3).min(9) as usize;
        let sorte = de(3 + difficulte);
        let a = 1 + de(9) as i64;
        let b = 2 + de(6) as i64;
        let v: Vec<i64>;
        let regle: String;
        match sorte {
            0 => {
                v = (0..6).map(|k| a + b * k).collect();
                regle = format!("on ajoute {b}");
            }
            1 => {
                v = (0..6).map(|k| 100 + a * 10 - b * k).collect();
                regle = format!("on enlève {b}");
            }
            2 => {
                let m = 2 + de(2) as i64;
                v = (0..6).map(|k| a * m.pow(k as u32)).collect();
                regle = format!("on multiplie par {m}");
            }
            3 => {
                v = (0..6).map(|k| (k + a) * (k + a)).collect();
                regle = "ce sont les carrés".into();
            }
            4 => {
                let mut w = vec![a, b];
                for k in 2..6 {
                    w.push(w[k - 1] + w[k - 2]);
                }
                v = w;
                regle = "chaque nombre est la somme des deux d'avant".into();
            }
            5 => {
                let mut w = vec![a];
                for k in 1..6 {
                    w.push(w[k - 1] + k as i64);
                }
                v = w;
                regle = "on ajoute 1, puis 2, puis 3…".into();
            }
            6 => {
                let mut w = vec![a];
                for k in 1..6 {
                    w.push(if k % 2 == 1 { w[k - 1] + b } else { w[k - 1] - 1 });
                }
                v = w;
                regle = format!("on ajoute {b}, puis on enlève 1, à tour de rôle");
            }
            7 => {
                let mut w = vec![a];
                for k in 1..6 {
                    w.push(w[k - 1] * 2 + 1);
                }
                v = w;
                regle = "on double et on ajoute 1".into();
            }
            8 => {
                let premiers = [2i64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43];
                let d = de(6);
                v = premiers[d..d + 6].to_vec();
                regle = "ce sont les nombres premiers".into();
            }
            9 => {
                v = (0..6).map(|k| (k + 1) * (k + 2) / 2 * a).collect();
                regle = format!("ce sont les nombres triangulaires fois {a}");
            }
            10 => {
                v = (0..6).map(|k| (k + 1) * (k + 1) * (k + 1)).collect();
                regle = "ce sont les cubes".into();
            }
            _ => {
                let mut w = vec![a, a + b];
                for k in 2..6 {
                    w.push(if k % 2 == 0 { w[k - 2] * 2 } else { w[k - 2] + b });
                }
                v = w;
                regle = "deux suites mêlées : une qui double, une qui avance".into();
            }
        }
        self.termes = v[..5].to_vec();
        self.reponse = v[5];
        self.regle = regle;
        self.saisie.clear();
    }
}

impl Jeu for Suites {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some((ok, ref mut t)) = self.retour {
            *t -= dt;
            if *t <= 0.0 || (e.clic && !ok) {
                self.retour = None;
                self.generer();
            }
            return;
        }
        for c in e.texte.chars() {
            if (c.is_ascii_digit() || (c == '-' && self.saisie.is_empty())) && self.saisie.len() < 8 {
                self.saisie.push(c);
            }
        }
        if e.efface {
            self.saisie.pop();
        }
        if e.j2.action() && !self.saisie.is_empty() {
            let ok = self.saisie.parse::<i64>().ok() == Some(self.reponse);
            if ok {
                self.score += 1;
            } else {
                self.vies = self.vies.saturating_sub(1);
            }
            self.retour = Some((ok, if ok { 0.7 } else { 3.0 }));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(25, 50, 60));
        let texte = self.termes.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("   ");
        t.texte(320.0, 120.0, &format!("{texte}   ?"), 30.0, Color32::WHITE);
        t.rect_rond(220.0, 190.0, 200.0, 50.0, 10.0, Color32::WHITE);
        t.texte(320.0, 215.0, &format!("{}▏", self.saisie), 26.0, gris(30));
        t.texte(320.0, 260.0, "Tape le nombre suivant puis Entrée", 13.0, gris(200));
        if let Some((ok, _)) = self.retour {
            let m = if ok { format!("Oui ! {}", self.regle) } else { format!("C'était {} : {}", self.reponse, self.regle) };
            t.texte(320.0, 310.0, &m, 16.0, if ok { rgb(130, 240, 150) } else { rgb(255, 160, 140) });
        }
        t.texte_g(20.0, 20.0, &"❤".repeat(self.vies as usize), 18.0, rgb(240, 80, 90));
        t.texte(590.0, 20.0, &format!("{} trouvées", self.score), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0 && self.retour.is_none()
    }
}
