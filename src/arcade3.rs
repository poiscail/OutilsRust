//! Salle d'arcade, jeux 3 : pingouin, grenouille, taupes, jonglage, hélicoptère, chat et souris,
//! pêche express, zombies à deux, pirates, orbite, balle dans les anneaux, boules de neige.
use crate::arcade::*;
use eframe::egui::Color32;
use std::f32::consts::{PI, TAU};

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🐧 Pingouin sur la banquise", aide: "↑ ↓ pour changer de couloir, Espace pour sauter les crevasses. Attrape les poissons.", creer: || Box::new(Pingouin::new()) },
        Def { nom: "🐸 Grenouille", aide: "Flèches ou ZQSD : traverse la route puis la rivière sur les troncs jusqu'aux nénuphars.", creer: || Box::new(Grenouille::new()) },
        Def { nom: "🔨 Taupes", aide: "Clique sur les taupes qui sortent. Pas sur les lapins ! 60 secondes.", creer: || Box::new(Taupes::new()) },
        Def { nom: "🤹 Jonglage", aide: "Clique sur une balle pour la relancer en l'air. Une nouvelle balle arrive de temps en temps.", creer: || Box::new(Jonglage::new()) },
        Def { nom: "🚁 Hélicoptère dans la grotte", aide: "Garde Espace ou le clic appuyé pour monter, lâche pour descendre.", creer: || Box::new(Helico::new()) },
        Def { nom: "🐱 Chat et souris", aide: "Flèches ou souris : attrape un maximum de souris avant qu'elles rentrent dans leur trou. 60 secondes.", creer: || Box::new(ChatSouris::new()) },
        Def { nom: "🎣 Pêche express", aide: "Bouge l'hameçon à la souris (ou ← →), Espace ou clic pour descendre puis remonter. 90 secondes.", creer: || Box::new(PecheExpress::new()) },
        Def { nom: "🧟 Zombies à deux", aide: "J1 : ZQSD et vise/tire à la souris. J2 : flèches, Entrée tire tout seul vers le zombie le plus proche.", creer: || Box::new(Zombies::new()) },
        Def { nom: "🏴‍☠ Pirates", aide: "← → pour tourner, ↑ pour avancer, Q tire à bâbord (gauche), D à tribord (droite). Coule les navires.", creer: || Box::new(Pirates::new()) },
        Def { nom: "🪐 Orbite", aide: "← → tourne le vaisseau, ↑ allume le moteur. Passe dans les anneaux sans t'écraser et sans tomber à court de carburant.", creer: || Box::new(Orbite::new()) },
        Def { nom: "🏀 Balle dans les anneaux", aide: "La balle rebondit toute seule : ← → (ou souris) pour la faire passer au centre des anneaux.", creer: || Box::new(Anneaux::new()) },
        Def { nom: "⛄ Boules de neige", aide: "ZQSD ou flèches pour bouger, clic tenu pour préparer une boule vers la souris. Ton équipe contre l'autre, 3 contre 3.", creer: || Box::new(BoulesNeige::new()) },
    ]
}

// ---------------- Pingouin ----------------

pub struct Pingouin {
    couloir: i32,
    y: f32,
    saut: f32,
    defile: f32,
    v: f32,
    trucs: Vec<(f32, i32, u8)>, // x monde, couloir, 0 crevasse / 1 poisson / 2 phoque
    score: i64,
    mort: bool,
}

impl Pingouin {
    pub fn new() -> Self {
        Pingouin { couloir: 1, y: 0.0, saut: 0.0, defile: 0.0, v: 220.0, trucs: vec![], score: 0, mort: false }
    }
}

fn y_couloir(c: i32) -> f32 {
    220.0 + c as f32 * 60.0
}

impl Jeu for Pingouin {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.v = (self.v + 4.0 * dt).min(500.0);
        self.defile += self.v * dt;
        if e.solo.appui[2] {
            self.couloir = (self.couloir - 1).max(0);
        }
        if e.solo.appui[3] {
            self.couloir = (self.couloir + 1).min(2);
        }
        self.y += (y_couloir(self.couloir) - self.y) * (dt * 12.0).min(1.0);
        if self.saut <= 0.0 && (e.solo.action() || e.clic) {
            self.saut = 0.6;
        }
        self.saut -= dt;
        let fin = self.trucs.last().map(|t| t.0).unwrap_or(self.defile + 300.0);
        if fin < self.defile + L + 100.0 {
            let x = fin + entre(90.0, 200.0);
            self.trucs.push((x, de(3) as i32, if rnd() < 0.45 { 1 } else if rnd() < 0.6 { 0 } else { 2 }));
        }
        let x = self.defile + 120.0;
        let en_l_air = self.saut > 0.0;
        let mut gagne = 0;
        let mut mort = false;
        self.trucs.retain(|t| {
            if t.1 == self.couloir && (t.0 - x).abs() < 20.0 {
                match t.2 {
                    1 => {
                        gagne += 10;
                        return false;
                    }
                    0 if !en_l_air => mort = true,
                    2 => mort = true,
                    _ => {}
                }
            }
            t.0 > self.defile - 50.0
        });
        self.score += gagne;
        self.mort = mort;
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(170, 220, 255));
        t.rect(0.0, 180.0, L, H - 180.0, rgb(240, 248, 255));
        for c in 0..3 {
            t.trait_(0.0, y_couloir(c) + 30.0, L, y_couloir(c) + 30.0, 1.0, rgb(200, 220, 240));
        }
        for tr in &self.trucs {
            let x = tr.0 - self.defile;
            let y = y_couloir(tr.1);
            match tr.2 {
                0 => t.rect_rond(x - 18.0, y - 6.0, 36.0, 14.0, 6.0, rgb(30, 60, 110)),
                1 => {
                    t.rect_rond(x - 10.0, y - 14.0, 20.0, 10.0, 5.0, rgb(255, 140, 60));
                    t.poly(&[(x + 8.0, y - 9.0), (x + 16.0, y - 15.0), (x + 16.0, y - 3.0)], rgb(255, 140, 60));
                }
                _ => {
                    t.rect_rond(x - 22.0, y - 22.0, 44.0, 22.0, 11.0, rgb(130, 130, 140));
                    t.rond(x - 14.0, y - 18.0, 2.0, Color32::BLACK);
                }
            }
        }
        let h = if self.saut > 0.0 { (self.saut / 0.6 * PI).sin() * 40.0 } else { 0.0 };
        let (x, y) = (120.0, self.y - h);
        t.rect_rond(x - 20.0, y - 14.0, 40.0, 20.0, 10.0, rgb(20, 20, 30));
        t.rect_rond(x - 12.0, y - 10.0, 26.0, 13.0, 6.0, Color32::WHITE);
        t.rond(x + 18.0, y - 12.0, 8.0, rgb(20, 20, 30));
        t.poly(&[(x + 24.0, y - 13.0), (x + 32.0, y - 11.0), (x + 24.0, y - 9.0)], rgb(255, 170, 0));
        t.rond(x + 20.0, y - 14.0, 2.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score + (self.defile / 40.0) as i64
    }
    fn fini(&self) -> bool {
        self.mort
    }
}

// ---------------- Grenouille ----------------

const CG: f32 = 32.0;

pub struct Grenouille {
    x: i32,
    y: i32,
    fx: f32,
    /// lignes : (y, sens, vitesse, longueurs/positions)
    voies: Vec<(i32, f32, f32, Vec<(f32, f32)>)>,
    arrivees: [bool; 5],
    vies: u32,
    score: i64,
    niveau: u32,
    plus_haut: i32,
}

impl Grenouille {
    pub fn new() -> Self {
        let mut g = Grenouille { x: 9, y: 11, fx: 9.0 * CG, voies: vec![], arrivees: [false; 5], vies: 3, score: 0, niveau: 0, plus_haut: 11 };
        g.niveau_suivant();
        g
    }
    fn niveau_suivant(&mut self) {
        self.niveau += 1;
        self.arrivees = [false; 5];
        let f = 1.0 + self.niveau as f32 * 0.15;
        self.voies.clear();
        // route : lignes 6 à 10, rivière : lignes 1 à 5
        for (k, y) in (6..=10).enumerate() {
            let sens = if k % 2 == 0 { -1.0 } else { 1.0 };
            let long = [40.0, 30.0, 70.0, 30.0, 45.0][k];
            let n = [3, 4, 2, 3, 3][k];
            let objets = (0..n).map(|i| (i as f32 * L / n as f32 + entre(0.0, 60.0), long)).collect();
            self.voies.push((y, sens, entre(50.0, 90.0) * f, objets));
        }
        for (k, y) in (1..=5).enumerate() {
            let sens = if k % 2 == 0 { 1.0 } else { -1.0 };
            let long = [120.0, 90.0, 150.0, 80.0, 110.0][k];
            let n = 3;
            let objets = (0..n).map(|i| (i as f32 * L / n as f32 + entre(0.0, 40.0), long)).collect();
            self.voies.push((y, sens, entre(40.0, 70.0) * f, objets));
        }
    }
    fn mourir(&mut self) {
        self.vies = self.vies.saturating_sub(1);
        self.x = 9;
        self.y = 11;
        self.fx = 9.0 * CG;
        self.plus_haut = 11;
    }
}

impl Jeu for Grenouille {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let m = e.solo;
        let (dx, dy) = if m.appui[0] { (-1, 0) } else if m.appui[1] { (1, 0) } else if m.appui[2] { (0, -1) } else if m.appui[3] { (0, 1) } else { (0, 0) };
        if dx != 0 || dy != 0 {
            self.fx = (self.fx + dx as f32 * CG).clamp(0.0, L - CG);
            self.y = (self.y + dy).clamp(0, 11);
            if self.y < self.plus_haut {
                self.plus_haut = self.y;
                self.score += 10;
            }
        }
        for v in &mut self.voies {
            for o in &mut v.3 {
                o.0 = (o.0 + v.1 * v.2 * dt).rem_euclid(L + o.1) ;
            }
        }
        let cx = self.fx + CG / 2.0;
        if (6..=10).contains(&self.y) {
            let v = self.voies.iter().find(|v| v.0 == self.y).unwrap();
            if v.3.iter().any(|o| {
                let x0 = o.0 - o.1;
                cx > x0 + 4.0 && cx < o.0 - 4.0
            }) {
                self.mourir();
            }
        } else if (1..=5).contains(&self.y) {
            let v = self.voies.iter().find(|v| v.0 == self.y).unwrap();
            let sur = v.3.iter().any(|o| cx > o.0 - o.1 && cx < o.0);
            if sur {
                self.fx += v.1 * v.2 * dt;
                if self.fx < -10.0 || self.fx > L - CG + 10.0 {
                    self.mourir();
                }
            } else {
                self.mourir();
            }
        } else if self.y == 0 {
            let k = ((cx / (L / 5.0)) as usize).min(4);
            let centre = (k as f32 + 0.5) * L / 5.0;
            if (cx - centre).abs() < 24.0 && !self.arrivees[k] {
                self.arrivees[k] = true;
                self.score += 100;
                self.x = 9;
                self.y = 11;
                self.fx = 9.0 * CG;
                self.plus_haut = 11;
                if self.arrivees.iter().all(|a| *a) {
                    self.score += 500;
                    self.niveau_suivant();
                }
            } else {
                self.mourir();
            }
        }
        self.x = (self.fx / CG) as i32;
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(20, 20, 20));
        t.rect(0.0, 0.0, L, CG, rgb(40, 120, 50));
        t.rect(0.0, CG, L, 5.0 * CG, rgb(30, 80, 170));
        t.rect(0.0, 6.0 * CG, L, 5.0 * CG, gris(50));
        t.rect(0.0, 11.0 * CG, L, CG, rgb(120, 80, 160));
        t.rect(0.0, 12.0 * CG, L, H - 12.0 * CG, gris(10));
        for k in 0..5 {
            let c = (k as f32 + 0.5) * L / 5.0;
            t.rond(c, CG / 2.0, 14.0, if self.arrivees[k] { rgb(255, 230, 60) } else { rgb(60, 170, 70) });
        }
        for v in &self.voies {
            let y = v.0 as f32 * CG;
            for o in &v.3 {
                let x0 = o.0 - o.1;
                if v.0 <= 5 {
                    t.rect_rond(x0, y + 4.0, o.1, CG - 8.0, 8.0, rgb(130, 80, 40));
                } else {
                    let c = [rgb(255, 80, 80), rgb(255, 200, 60), rgb(80, 200, 255), rgb(200, 120, 255), rgb(255, 140, 60)][(v.0 - 6) as usize];
                    t.rect_rond(x0, y + 5.0, o.1, CG - 10.0, 4.0, c);
                }
            }
        }
        let (x, y) = (self.fx + CG / 2.0, self.y as f32 * CG + CG / 2.0);
        t.rond(x, y, 12.0, rgb(80, 230, 80));
        t.rond(x - 5.0, y - 8.0, 4.0, Color32::WHITE);
        t.rond(x + 5.0, y - 8.0, 4.0, Color32::WHITE);
        t.texte_g(10.0, 12.0 * CG + 14.0, &format!("❤ {}   niveau {}", self.vies, self.niveau), 14.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
}

// ---------------- Taupes ----------------

pub struct Taupes {
    trous: [(f32, u8, f32); 9], // temps restant dehors, 0 rien 1 taupe 2 lapin, coup
    temps: f32,
    prochaine: f32,
    score: i64,
    maillet: (f32, f32, f32),
}

fn trou(k: usize) -> (f32, f32) {
    (180.0 + (k % 3) as f32 * 140.0, 120.0 + (k / 3) as f32 * 100.0)
}

impl Taupes {
    pub fn new() -> Self {
        Taupes { trous: [(0.0, 0, 0.0); 9], temps: 60.0, prochaine: 0.5, score: 0, maillet: (0.0, 0.0, 0.0) }
    }
}

impl Jeu for Taupes {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        self.prochaine -= dt;
        self.maillet.2 -= dt;
        let vitesse = 1.0 + (60.0 - self.temps) / 30.0;
        if self.prochaine <= 0.0 {
            self.prochaine = entre(0.3, 0.8) / vitesse;
            let k = de(9);
            if self.trous[k].1 == 0 {
                self.trous[k] = (entre(0.6, 1.2) / vitesse * 1.5, if rnd() < 0.15 { 2 } else { 1 }, 0.0);
            }
        }
        for tr in &mut self.trous {
            tr.0 -= dt;
            tr.2 -= dt;
            if tr.0 <= 0.0 {
                tr.1 = 0;
            }
        }
        if let (Some(s), true) = (e.souris, e.clic) {
            self.maillet = (s.x, s.y, 0.15);
            for k in 0..9 {
                let (x, y) = trou(k);
                if self.trous[k].1 != 0 && dans(s.x, s.y, x - 40.0, y - 60.0, 80.0, 80.0) {
                    self.score += if self.trous[k].1 == 1 { 10 } else { -30 };
                    self.trous[k] = (0.25, 0, 0.25);
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(110, 190, 90));
        for k in 0..9 {
            let (x, y) = trou(k);
            t.rect_rond(x - 45.0, y - 8.0, 90.0, 26.0, 13.0, rgb(70, 45, 25));
            match self.trous[k].1 {
                1 => {
                    t.rect_rond(x - 26.0, y - 50.0, 52.0, 56.0, 24.0, rgb(130, 90, 60));
                    t.rond(x - 9.0, y - 32.0, 4.0, Color32::BLACK);
                    t.rond(x + 9.0, y - 32.0, 4.0, Color32::BLACK);
                    t.rond(x, y - 22.0, 6.0, rgb(255, 150, 160));
                }
                2 => {
                    t.rect_rond(x - 24.0, y - 46.0, 48.0, 52.0, 22.0, Color32::WHITE);
                    t.rect_rond(x - 16.0, y - 80.0, 10.0, 36.0, 5.0, Color32::WHITE);
                    t.rect_rond(x + 6.0, y - 80.0, 10.0, 36.0, 5.0, Color32::WHITE);
                    t.rond(x - 8.0, y - 30.0, 3.0, Color32::BLACK);
                    t.rond(x + 8.0, y - 30.0, 3.0, Color32::BLACK);
                }
                _ => {
                    if self.trous[k].2 > 0.0 {
                        t.texte(x, y - 30.0, "💫", 26.0, Color32::WHITE);
                    }
                }
            }
            t.rect_rond(x - 45.0, y + 4.0, 90.0, 14.0, 7.0, rgb(90, 60, 30));
        }
        if self.maillet.2 > 0.0 {
            t.rect_rond(self.maillet.0 - 25.0, self.maillet.1 - 12.0, 50.0, 24.0, 6.0, rgb(160, 60, 30));
        }
        t.texte(320.0, 25.0, &format!("{:.0} s", self.temps.max(0.0)), 22.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.score.max(0)
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Jonglage ----------------

pub struct Jonglage {
    balles: Vec<(f32, f32, f32, f32, Color32)>,
    temps: f32,
    prochaine: f32,
    touches: i64,
    tombee: bool,
    parti: bool,
}

impl Jonglage {
    pub fn new() -> Self {
        Jonglage { balles: vec![(320.0, 250.0, 0.0, 0.0, rgb(255, 80, 80))], temps: 0.0, prochaine: 8.0, touches: 0, tombee: false, parti: false }
    }
}

impl Jeu for Jonglage {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.parti {
            if e.clic {
                self.parti = true;
                self.balles[0].3 = -420.0;
            }
            return;
        }
        self.temps += dt;
        self.prochaine -= dt;
        if self.prochaine <= 0.0 && self.balles.len() < 6 {
            self.prochaine = 12.0;
            let c = [rgb(80, 200, 255), rgb(255, 210, 60), rgb(120, 230, 120), rgb(220, 120, 255), rgb(255, 150, 60)][self.balles.len() % 5];
            self.balles.push((entre(150.0, 490.0), -20.0, 0.0, 50.0, c));
        }
        let g = 380.0;
        for b in &mut self.balles {
            b.3 += g * dt;
            b.0 += b.2 * dt;
            b.1 += b.3 * dt;
            if b.0 < 20.0 || b.0 > L - 20.0 {
                b.2 = -b.2;
                b.0 = b.0.clamp(20.0, L - 20.0);
            }
            if b.1 > H + 20.0 {
                self.tombee = true;
            }
        }
        if let (Some(s), true) = (e.souris, e.clic) {
            if let Some(b) = self.balles.iter_mut().filter(|b| dist((b.0, b.1), (s.x, s.y)) < 34.0).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
                b.3 = -entre(380.0, 440.0);
                b.2 = (b.0 - s.x) * 6.0 + entre(-30.0, 30.0);
                self.touches += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 20, 60));
        t.rect(0.0, H - 20.0, L, 20.0, rgb(120, 40, 40));
        for b in &self.balles {
            t.rond(b.0, b.1, 20.0, b.4);
            t.rond(b.0 - 6.0, b.1 - 6.0, 5.0, Color32::from_white_alpha(120));
        }
        let txt = if self.parti { format!("{} balle(s) · prochaine dans {:.0} s", self.balles.len(), self.prochaine.max(0.0)) } else { "Clique sur la balle pour commencer".to_string() };
        t.texte(320.0, 25.0, &txt, 16.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.touches
    }
    fn fini(&self) -> bool {
        self.tombee
    }
}

// ---------------- Hélicoptère dans la grotte ----------------

pub struct Helico {
    y: f32,
    vy: f32,
    defile: f32,
    /// haut, bas de la grotte tous les 20 px
    parois: Vec<(f32, f32)>,
    blocs: Vec<(f32, f32)>,
    mort: bool,
    fumee: Vec<(f32, f32, f32)>,
}

impl Helico {
    pub fn new() -> Self {
        let mut h = Helico { y: 200.0, vy: 0.0, defile: 0.0, parois: vec![], blocs: vec![], mort: false, fumee: vec![] };
        for _ in 0..40 {
            h.parois.push((60.0, 340.0));
        }
        h
    }
    fn paroi(&self, x: f32) -> (f32, f32) {
        let k = (x / 20.0) as usize;
        self.parois.get(k).copied().unwrap_or((60.0, 340.0))
    }
}

impl Jeu for Helico {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let v = 200.0 + self.defile / 100.0;
        self.defile += v * dt;
        let monte = e.solo.a || e.tenu || e.solo.h;
        self.vy += if monte { -700.0 } else { 600.0 } * dt;
        self.vy = self.vy.clamp(-300.0, 350.0);
        self.y += self.vy * dt;
        while (self.parois.len() as f32) * 20.0 < self.defile + L + 40.0 {
            let (h, b) = *self.parois.last().unwrap();
            let ecart = (280.0 - self.defile / 150.0).max(150.0);
            let milieu = ((h + b) / 2.0 + entre(-14.0, 14.0)).clamp(ecart / 2.0 + 10.0, H - ecart / 2.0 - 10.0);
            self.parois.push((milieu - ecart / 2.0, milieu + ecart / 2.0));
            if rnd() < 0.06 {
                self.blocs.push(((self.parois.len() as f32) * 20.0, entre(milieu - ecart / 3.0, milieu + ecart / 3.0)));
            }
        }
        let x = self.defile + 120.0;
        let (h, b) = self.paroi(x);
        if self.y - 10.0 < h || self.y + 10.0 > b {
            self.mort = true;
        }
        if self.blocs.iter().any(|bl| (bl.0 - x).abs() < 22.0 && (bl.1 - self.y).abs() < 38.0) {
            self.mort = true;
        }
        self.fumee.push((x - 20.0, self.y, 0.6));
        for f in &mut self.fumee {
            f.2 -= dt;
        }
        self.fumee.retain(|f| f.2 > 0.0);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(15, 25, 30));
        let k0 = (self.defile / 20.0) as usize;
        for k in k0..k0 + 34 {
            let Some(&(h, b)) = self.parois.get(k) else { continue };
            let x = k as f32 * 20.0 - self.defile;
            t.rect(x, 0.0, 21.0, h, rgb(60, 160, 90));
            t.rect(x, b, 21.0, H - b, rgb(60, 160, 90));
        }
        for bl in &self.blocs {
            t.rect(bl.0 - self.defile - 10.0, bl.1 - 35.0, 20.0, 70.0, rgb(60, 160, 90));
        }
        for f in &self.fumee {
            t.rond(f.0 - self.defile, f.1, 4.0 + (0.6 - f.2) * 10.0, Color32::from_white_alpha((f.2 * 100.0) as u8));
        }
        let y = self.y;
        t.rect_rond(100.0, y - 9.0, 36.0, 18.0, 9.0, rgb(255, 200, 40));
        t.rect(80.0, y - 3.0, 24.0, 5.0, rgb(255, 200, 40));
        t.trait_(98.0, y - 15.0, 138.0, y - 15.0, 2.0, gris(200));
        t.rond(126.0, y - 2.0, 5.0, rgb(120, 200, 255));
    }
    fn score(&self) -> i64 {
        (self.defile / 10.0) as i64
    }
    fn fini(&self) -> bool {
        self.mort
    }
}

// ---------------- Chat et souris ----------------

pub struct ChatSouris {
    chat: (f32, f32),
    souris: Vec<(f32, f32, f32, f32)>,
    trous: [(f32, f32); 4],
    temps: f32,
    prochaine: f32,
    attrapees: i64,
    sauvees: i64,
}

impl ChatSouris {
    pub fn new() -> Self {
        ChatSouris { chat: (320.0, 200.0), souris: vec![], trous: [(20.0, 20.0), (620.0, 20.0), (20.0, 380.0), (620.0, 380.0)], temps: 60.0, prochaine: 0.0, attrapees: 0, sauvees: 0 }
    }
}

impl Jeu for ChatSouris {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        self.prochaine -= dt;
        if self.prochaine <= 0.0 {
            self.prochaine = entre(0.6, 1.4);
            self.souris.push((entre(150.0, 490.0), entre(100.0, 300.0), 0.0, 0.0));
        }
        if e.solo.ax() != 0.0 || e.solo.ay() != 0.0 {
            self.chat.0 += e.solo.ax() * 260.0 * dt;
            self.chat.1 += e.solo.ay() * 260.0 * dt;
        } else if let Some(s) = e.souris {
            let (dx, dy) = (s.x - self.chat.0, s.y - self.chat.1);
            let n = (dx * dx + dy * dy).sqrt();
            if n > 3.0 {
                let v = 260.0f32.min(n / dt.max(0.001));
                self.chat.0 += dx / n * v * dt;
                self.chat.1 += dy / n * v * dt;
            }
        }
        self.chat = (self.chat.0.clamp(15.0, L - 15.0), self.chat.1.clamp(15.0, H - 15.0));
        let chat = self.chat;
        let trous = self.trous;
        for s in &mut self.souris {
            // va vers le trou le plus proche en fuyant le chat
            let trou = trous.iter().min_by(|a, b| dist(**a, (s.0, s.1)).partial_cmp(&dist(**b, (s.0, s.1))).unwrap()).unwrap();
            let (mut dx, mut dy) = (trou.0 - s.0, trou.1 - s.1);
            let n = (dx * dx + dy * dy).sqrt().max(1.0);
            dx /= n;
            dy /= n;
            let dc = dist(chat, (s.0, s.1));
            if dc < 120.0 {
                let (fx, fy) = ((s.0 - chat.0) / dc.max(1.0), (s.1 - chat.1) / dc.max(1.0));
                dx += fx * 1.2;
                dy += fy * 1.2;
            }
            dx += entre(-0.5, 0.5);
            dy += entre(-0.5, 0.5);
            let n = (dx * dx + dy * dy).sqrt().max(0.01);
            s.2 += (dx / n * 150.0 - s.2) * (dt * 5.0).min(1.0);
            s.3 += (dy / n * 150.0 - s.3) * (dt * 5.0).min(1.0);
            s.0 = (s.0 + s.2 * dt).clamp(5.0, L - 5.0);
            s.1 = (s.1 + s.3 * dt).clamp(5.0, H - 5.0);
        }
        let mut pris = 0;
        let mut sauves = 0;
        self.souris.retain(|s| {
            if dist(chat, (s.0, s.1)) < 22.0 {
                pris += 1;
                return false;
            }
            if trous.iter().any(|t| dist(*t, (s.0, s.1)) < 16.0) {
                sauves += 1;
                return false;
            }
            true
        });
        self.attrapees += pris;
        self.sauvees += sauves;
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(230, 200, 160));
        for k in 0..10 {
            t.trait_(0.0, k as f32 * 40.0, L, k as f32 * 40.0, 1.0, rgb(210, 180, 140));
        }
        for tr in &self.trous {
            t.rond(tr.0, tr.1, 18.0, rgb(40, 30, 20));
        }
        for s in &self.souris {
            t.rond(s.0, s.1, 7.0, gris(140));
            t.rond(s.0 - 4.0, s.1 - 6.0, 3.5, gris(170));
            t.rond(s.0 + 4.0, s.1 - 6.0, 3.5, gris(170));
        }
        let (x, y) = self.chat;
        t.rond(x, y, 16.0, rgb(255, 150, 50));
        t.poly(&[(x - 14.0, y - 6.0), (x - 10.0, y - 22.0), (x - 3.0, y - 12.0)], rgb(255, 150, 50));
        t.poly(&[(x + 14.0, y - 6.0), (x + 10.0, y - 22.0), (x + 3.0, y - 12.0)], rgb(255, 150, 50));
        t.rond(x - 5.0, y - 3.0, 2.5, rgb(40, 140, 40));
        t.rond(x + 5.0, y - 3.0, 2.5, rgb(40, 140, 40));
        t.texte(320.0, 20.0, &format!("{:.0} s · attrapées {} · rentrées au trou {}", self.temps.max(0.0), self.attrapees, self.sauvees), 15.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.attrapees
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Pêche express ----------------

pub struct PecheExpress {
    x: f32,
    prof: f32,
    descend: Option<bool>,
    poissons: Vec<(f32, f32, f32, u8)>,
    attrape: Option<u8>,
    temps: f32,
    score: i64,
}

impl PecheExpress {
    pub fn new() -> Self {
        let mut p = PecheExpress { x: 320.0, prof: 0.0, descend: None, poissons: vec![], attrape: None, temps: 90.0, score: 0 };
        for _ in 0..10 {
            p.ajouter();
        }
        p
    }
    fn ajouter(&mut self) {
        let sorte = if rnd() < 0.5 { 0 } else if rnd() < 0.6 { 1 } else if rnd() < 0.7 { 2 } else { 3 };
        let y = match sorte {
            0 => entre(120.0, 200.0),
            1 => entre(180.0, 280.0),
            2 => entre(250.0, 340.0),
            _ => entre(320.0, 370.0),
        };
        let sens = if rnd() < 0.5 { -1.0 } else { 1.0 };
        self.poissons.push((if sens > 0.0 { -30.0 } else { L + 30.0 }, y, sens * entre(40.0, 120.0) * (1.0 + sorte as f32 * 0.3), sorte));
    }
}

impl Jeu for PecheExpress {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        if self.descend.is_none() {
            if e.solo.ax() != 0.0 {
                self.x += e.solo.ax() * 250.0 * dt;
            } else if let Some(s) = e.souris {
                self.x += (s.x - self.x).clamp(-250.0 * dt, 250.0 * dt);
            }
            self.x = self.x.clamp(20.0, L - 20.0);
            if e.solo.action() || e.clic {
                self.descend = Some(true);
            }
        }
        match self.descend {
            Some(true) => {
                self.prof += 260.0 * dt;
                if (e.solo.action() || e.clic) && self.prof > 20.0 || self.prof > 290.0 {
                    self.descend = Some(false);
                }
            }
            Some(false) => {
                self.prof -= if self.attrape.is_some() { 180.0 } else { 320.0 } * dt;
                if self.prof <= 0.0 {
                    self.prof = 0.0;
                    self.descend = None;
                    if let Some(s) = self.attrape.take() {
                        self.score += [10, 25, 50, 100][s as usize];
                    }
                }
            }
            None => {}
        }
        let h = (self.x, 80.0 + self.prof);
        for p in &mut self.poissons {
            p.0 += p.2 * dt;
        }
        if self.attrape.is_none() && self.descend.is_some() {
            if let Some(i) = self.poissons.iter().position(|p| dist((p.0, p.1), h) < 18.0) {
                self.attrape = Some(self.poissons.remove(i).3);
                self.descend = Some(false);
            }
        }
        self.poissons.retain(|p| p.0 > -40.0 && p.0 < L + 40.0);
        while self.poissons.len() < 10 {
            self.ajouter();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 210, 250));
        t.rect(0.0, 100.0, L, H - 100.0, rgb(30, 110, 180));
        t.rect(0.0, 300.0, L, 100.0, rgb(20, 80, 140));
        let couleurs = [rgb(255, 200, 60), rgb(255, 120, 60), rgb(200, 80, 220), rgb(240, 40, 60)];
        for p in &self.poissons {
            let s = 1.0 + p.3 as f32 * 0.3;
            let c = couleurs[p.3 as usize];
            let d = p.2.signum();
            t.rect_rond(p.0 - 12.0 * s, p.1 - 6.0 * s, 24.0 * s, 12.0 * s, 6.0 * s, c);
            t.poly(&[(p.0 - d * 12.0 * s, p.1), (p.0 - d * 20.0 * s, p.1 - 7.0 * s), (p.0 - d * 20.0 * s, p.1 + 7.0 * s)], c);
            t.rond(p.0 + d * 6.0 * s, p.1 - 2.0, 2.0, Color32::BLACK);
        }
        t.rect_rond(self.x - 40.0, 80.0, 80.0, 20.0, 8.0, rgb(150, 90, 40));
        let hy = 80.0 + self.prof;
        t.trait_(self.x, 80.0, self.x, hy, 1.5, gris(30));
        t.cercle(self.x + 4.0, hy, 5.0, 2.0, gris(200));
        if let Some(s) = self.attrape {
            t.rond(self.x, hy + 8.0, 9.0 + s as f32 * 2.0, couleurs[s as usize]);
        }
        t.texte(320.0, 30.0, &format!("{:.0} s · plus c'est profond, plus ça rapporte", self.temps.max(0.0)), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Zombies à deux ----------------

pub struct Zombies {
    j: [(f32, f32, f32); 2], // x, y, vie
    zombies: Vec<(f32, f32, f32)>,
    balles: Vec<(f32, f32, f32, f32, f32)>,
    recharge: [f32; 2],
    vague: u32,
    a_venir: u32,
    prochaine: f32,
    score: i64,
}

impl Zombies {
    pub fn new() -> Self {
        Zombies { j: [(280.0, 200.0, 100.0), (360.0, 200.0, 100.0)], zombies: vec![], balles: vec![], recharge: [0.0; 2], vague: 1, a_venir: 8, prochaine: 1.0, score: 0 }
    }
}

impl Jeu for Zombies {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let cmds = [e.j1, e.j2];
        for k in 0..2 {
            if self.j[k].2 <= 0.0 {
                continue;
            }
            self.j[k].0 = (self.j[k].0 + cmds[k].ax() * 200.0 * dt).clamp(10.0, L - 10.0);
            self.j[k].1 = (self.j[k].1 + cmds[k].ay() * 200.0 * dt).clamp(10.0, H - 10.0);
            self.recharge[k] -= dt;
        }
        // J1 tire vers la souris
        if self.j[0].2 > 0.0 && self.recharge[0] <= 0.0 && e.tenu {
            if let Some(s) = e.souris {
                let (dx, dy) = (s.x - self.j[0].0, s.y - self.j[0].1);
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                self.balles.push((self.j[0].0, self.j[0].1, dx / n * 520.0, dy / n * 520.0, 1.0));
                self.recharge[0] = 0.15;
            }
        }
        // J2 vise le plus proche
        if self.j[1].2 > 0.0 && self.recharge[1] <= 0.0 && e.j2.a {
            if let Some(z) = self.zombies.iter().min_by(|a, b| dist((a.0, a.1), (self.j[1].0, self.j[1].1)).partial_cmp(&dist((b.0, b.1), (self.j[1].0, self.j[1].1))).unwrap()) {
                let (dx, dy) = (z.0 - self.j[1].0, z.1 - self.j[1].1);
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                self.balles.push((self.j[1].0, self.j[1].1, dx / n * 520.0, dy / n * 520.0, 1.0));
                self.recharge[1] = 0.2;
            }
        }
        self.prochaine -= dt;
        if self.a_venir > 0 && self.prochaine <= 0.0 {
            self.prochaine = (1.0 - self.vague as f32 * 0.07).max(0.25);
            self.a_venir -= 1;
            let a = entre(0.0, TAU);
            self.zombies.push((320.0 + a.cos() * 400.0, 200.0 + a.sin() * 300.0, 2.0 + self.vague as f32 * 0.5));
        }
        if self.a_venir == 0 && self.zombies.is_empty() {
            self.vague += 1;
            self.a_venir = 8 + self.vague * 3;
            for j in &mut self.j {
                if j.2 > 0.0 {
                    j.2 = (j.2 + 30.0).min(100.0);
                }
            }
        }
        let vivants: Vec<(f32, f32)> = self.j.iter().filter(|j| j.2 > 0.0).map(|j| (j.0, j.1)).collect();
        for z in &mut self.zombies {
            if let Some(c) = vivants.iter().min_by(|a, b| dist(**a, (z.0, z.1)).partial_cmp(&dist(**b, (z.0, z.1))).unwrap()) {
                let (dx, dy) = (c.0 - z.0, c.1 - z.1);
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                let v = 45.0 + self.vague as f32 * 4.0;
                z.0 += dx / n * v * dt;
                z.1 += dy / n * v * dt;
            }
        }
        for b in &mut self.balles {
            b.0 += b.2 * dt;
            b.1 += b.3 * dt;
            b.4 -= dt;
            for z in &mut self.zombies {
                if b.4 > 0.0 && dist((b.0, b.1), (z.0, z.1)) < 14.0 {
                    z.2 -= 1.0;
                    b.4 = 0.0;
                }
            }
        }
        self.balles.retain(|b| b.4 > 0.0);
        let avant = self.zombies.len();
        self.zombies.retain(|z| z.2 > 0.0);
        self.score += ((avant - self.zombies.len()) * 10) as i64;
        for j in &mut self.j {
            if j.2 > 0.0 {
                let n = self.zombies.iter().filter(|z| dist((z.0, z.1), (j.0, j.1)) < 20.0).count();
                j.2 -= n as f32 * 25.0 * dt;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 70, 50));
        for k in 0..30 {
            t.rond((k * 131 % 640) as f32, (k * 71 % 400) as f32, 14.0, rgb(55, 64, 46));
        }
        for z in &self.zombies {
            t.rond(z.0, z.1, 12.0, rgb(110, 170, 90));
            t.rond(z.0 - 4.0, z.1 - 3.0, 2.0, rgb(200, 30, 30));
            t.rond(z.0 + 4.0, z.1 - 3.0, 2.0, rgb(200, 30, 30));
        }
        for b in &self.balles {
            t.rond(b.0, b.1, 2.5, rgb(255, 240, 120));
        }
        let c = [rgb(230, 70, 100), rgb(70, 140, 240)];
        for k in 0..2 {
            let j = self.j[k];
            if j.2 > 0.0 {
                t.rond(j.0, j.1, 11.0, c[k]);
                t.jauge(j.0 - 15.0, j.1 - 20.0, 30.0, 4.0, j.2 / 100.0, rgb(80, 230, 80));
            } else {
                t.texte(j.0, j.1, "✝", 18.0, gris(200));
            }
        }
        t.texte(320.0, 16.0, &format!("Vague {} · zombies restants {}", self.vague, self.a_venir as usize + self.zombies.len()), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.j.iter().all(|j| j.2 <= 0.0)
    }
}

// ---------------- Pirates ----------------

struct Navire {
    x: f32,
    y: f32,
    a: f32,
    v: f32,
    coque: f32,
    recharge: f32,
}

pub struct Pirates {
    moi: Navire,
    ennemis: Vec<Navire>,
    boulets: Vec<(f32, f32, f32, f32, f32, bool)>,
    coules: i64,
    vague: u32,
    eclats: Vec<(f32, f32, f32)>,
}

impl Pirates {
    pub fn new() -> Self {
        let mut p = Pirates { moi: Navire { x: 320.0, y: 200.0, a: 0.0, v: 0.0, coque: 100.0, recharge: 0.0 }, ennemis: vec![], boulets: vec![], coules: 0, vague: 0, eclats: vec![] };
        p.vague_suivante();
        p
    }
    fn vague_suivante(&mut self) {
        self.vague += 1;
        for _ in 0..self.vague.min(5) {
            let a = entre(0.0, TAU);
            self.ennemis.push(Navire { x: 320.0 + a.cos() * 300.0, y: 200.0 + a.sin() * 180.0, a: a + PI, v: 50.0, coque: 60.0, recharge: entre(1.0, 3.0) });
        }
    }
    fn bordee(n: &Navire, cote: f32, ami: bool) -> Vec<(f32, f32, f32, f32, f32, bool)> {
        let a = n.a + cote * PI / 2.0;
        (-1..=1).map(|k| {
            let (ox, oy) = (n.a.cos() * k as f32 * 10.0, n.a.sin() * k as f32 * 10.0);
            (n.x + ox, n.y + oy, a.cos() * 260.0 + n.a.cos() * n.v, a.sin() * 260.0 + n.a.sin() * n.v, 0.9, ami)
        }).collect()
    }
}

impl Jeu for Pirates {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let m = &mut self.moi;
        m.a += e.j2.ax() * 1.5 * dt * (m.v / 80.0).clamp(0.3, 1.0);
        if e.j2.h || e.j1.h {
            m.v = (m.v + 60.0 * dt).min(110.0);
        } else {
            m.v = (m.v - 30.0 * dt).max(20.0);
        }
        if e.j1.ax() == 0.0 {
        }
        m.x = (m.x + m.a.cos() * m.v * dt).clamp(20.0, L - 20.0);
        m.y = (m.y + m.a.sin() * m.v * dt).clamp(20.0, H - 20.0);
        m.recharge -= dt;
        let (gauche, droite) = (e.j1.appui[0], e.j1.appui[1]);
        if m.recharge <= 0.0 && (gauche || droite) {
            let cote = if gauche { -1.0 } else { 1.0 };
            let b = Self::bordee(m, cote, true);
            self.boulets.extend(b);
            self.moi.recharge = 1.0;
        }
        let (mx, my) = (self.moi.x, self.moi.y);
        let mut nouveaux = vec![];
        for n in &mut self.ennemis {
            // tourne pour présenter son flanc
            let vers = (my - n.y).atan2(mx - n.x);
            let d = dist((n.x, n.y), (mx, my));
            let voulu = if d > 160.0 { vers } else { vers + PI / 2.0 };
            let diff = (voulu - n.a + PI).rem_euclid(TAU) - PI;
            n.a += diff.clamp(-0.8 * dt, 0.8 * dt);
            n.x = (n.x + n.a.cos() * n.v * dt).clamp(20.0, L - 20.0);
            n.y = (n.y + n.a.sin() * n.v * dt).clamp(20.0, H - 20.0);
            n.recharge -= dt;
            if n.recharge <= 0.0 && d < 260.0 {
                let cote_angle = (vers - n.a + PI).rem_euclid(TAU) - PI;
                if (cote_angle.abs() - PI / 2.0).abs() < 0.5 {
                    nouveaux.extend(Self::bordee(n, cote_angle.signum(), false));
                    n.recharge = entre(2.0, 3.5);
                }
            }
        }
        self.boulets.extend(nouveaux);
        for b in &mut self.boulets {
            b.0 += b.2 * dt;
            b.1 += b.3 * dt;
            b.4 -= dt;
            if b.4 <= 0.0 {
                self.eclats.push((b.0, b.1, 0.4));
            }
            if b.5 {
                for n in &mut self.ennemis {
                    if b.4 > 0.0 && dist((b.0, b.1), (n.x, n.y)) < 20.0 {
                        n.coque -= 15.0;
                        b.4 = 0.0;
                    }
                }
            } else if b.4 > 0.0 && dist((b.0, b.1), (self.moi.x, self.moi.y)) < 20.0 {
                self.moi.coque -= 8.0;
                b.4 = 0.0;
            }
        }
        self.boulets.retain(|b| b.4 > 0.0);
        for e in &mut self.eclats {
            e.2 -= dt;
        }
        self.eclats.retain(|e| e.2 > 0.0);
        let avant = self.ennemis.len();
        self.ennemis.retain(|n| n.coque > 0.0);
        self.coules += (avant - self.ennemis.len()) as i64;
        if self.ennemis.is_empty() {
            self.moi.coque = (self.moi.coque + 25.0).min(100.0);
            self.vague_suivante();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 100, 160));
        for k in 0..40 {
            let x = (k * 97 % 640) as f32;
            let y = (k * 61 % 400) as f32;
            t.trait_(x, y, x + 12.0, y, 1.5, rgb(80, 150, 200));
        }
        let dessine = |n: &Navire, c: Color32| {
            let (ca, sa) = (n.a.cos(), n.a.sin());
            let p = |l: f32, w: f32| (n.x + ca * l - sa * w, n.y + sa * l + ca * w);
            t.poly(&[p(22.0, 0.0), p(8.0, 9.0), p(-18.0, 8.0), p(-18.0, -8.0), p(8.0, -9.0)], rgb(120, 70, 30));
            let v = p(0.0, 0.0);
            t.rect_rond(v.0 - 4.0, v.1 - 12.0, 8.0, 24.0, 3.0, c);
            t.jauge(n.x - 18.0, n.y - 22.0, 36.0, 4.0, n.coque / if c == Color32::WHITE { 100.0 } else { 60.0 }, rgb(80, 230, 80));
        };
        for n in &self.ennemis {
            dessine(n, gris(30));
        }
        dessine(&self.moi, Color32::WHITE);
        for b in &self.boulets {
            t.rond(b.0, b.1, 3.0, gris(20));
        }
        for e in &self.eclats {
            t.cercle(e.0, e.1, 4.0 + (0.4 - e.2) * 20.0, 1.5, Color32::from_white_alpha((e.2 * 400.0) as u8));
        }
        t.texte(320.0, 16.0, &format!("Vague {} · coulés {} · canons {}", self.vague, self.coules, if self.moi.recharge <= 0.0 { "prêts" } else { "..." }), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.coules * 100
    }
    fn fini(&self) -> bool {
        self.moi.coque <= 0.0
    }
}

// ---------------- Orbite ----------------

pub struct Orbite {
    p: (f32, f32),
    v: (f32, f32),
    a: f32,
    carburant: f32,
    anneau: (f32, f32, f32),
    passes: i64,
    mort: bool,
    moteur: bool,
}

const ASTRE: (f32, f32) = (320.0, 200.0);
const GM: f32 = 2_400_000.0;

impl Orbite {
    pub fn new() -> Self {
        let r = 140.0;
        let v = (GM / r).sqrt();
        let mut o = Orbite { p: (ASTRE.0 + r, ASTRE.1), v: (0.0, -v), a: -PI / 2.0, carburant: 1.0, anneau: (0.0, 0.0, 0.0), passes: 0, mort: false, moteur: false };
        o.nouvel_anneau();
        o
    }
    fn nouvel_anneau(&mut self) {
        let r = entre(80.0, 190.0);
        let a = entre(0.0, TAU);
        self.anneau = (ASTRE.0 + a.cos() * r * 1.4, ASTRE.1 + a.sin() * r, 22.0);
    }
}

impl Jeu for Orbite {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.a += e.solo.ax() * 3.0 * dt;
        self.moteur = (e.solo.h || e.solo.a) && self.carburant > 0.0;
        for _ in 0..8 {
            let d = dt / 8.0;
            let (dx, dy) = (ASTRE.0 - self.p.0, ASTRE.1 - self.p.1);
            let r2 = dx * dx + dy * dy;
            let r = r2.sqrt();
            let g = GM / r2;
            self.v.0 += dx / r * g * d;
            self.v.1 += dy / r * g * d;
            if self.moteur {
                self.v.0 += self.a.cos() * 60.0 * d;
                self.v.1 += self.a.sin() * 60.0 * d;
            }
            self.p.0 += self.v.0 * d;
            self.p.1 += self.v.1 * d;
            if r < 42.0 {
                self.mort = true;
            }
        }
        if self.moteur {
            self.carburant -= dt * 0.08;
        }
        if dist(self.p, ASTRE) > 900.0 {
            self.mort = true;
        }
        if dist(self.p, (self.anneau.0, self.anneau.1)) < self.anneau.2 {
            self.passes += 1;
            self.carburant = (self.carburant + 0.15).min(1.0);
            self.nouvel_anneau();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(4, 4, 16));
        for k in 0..70 {
            t.rond((k * 89 % 640) as f32, (k * 47 % 400) as f32, 1.0, gris(140));
        }
        t.rond(ASTRE.0, ASTRE.1, 40.0, rgb(70, 130, 220));
        t.rond(ASTRE.0 - 10.0, ASTRE.1 - 8.0, 14.0, rgb(80, 180, 100));
        t.rond(ASTRE.0 + 14.0, ASTRE.1 + 10.0, 10.0, rgb(80, 180, 100));
        // trajectoire prévue
        let (mut p, mut v) = (self.p, self.v);
        let mut pts = vec![];
        for i in 0..240 {
            let d = 0.02;
            let (dx, dy) = (ASTRE.0 - p.0, ASTRE.1 - p.1);
            let r2 = dx * dx + dy * dy;
            let r = r2.sqrt();
            if r < 40.0 {
                break;
            }
            v.0 += dx / r * GM / r2 * d;
            v.1 += dy / r * GM / r2 * d;
            p.0 += v.0 * d;
            p.1 += v.1 * d;
            if i % 3 == 0 {
                pts.push(p);
            }
        }
        for q in pts {
            t.rond(q.0, q.1, 1.0, rgb(100, 100, 160));
        }
        t.cercle(self.anneau.0, self.anneau.1, self.anneau.2, 3.0, rgb(255, 210, 60));
        let (c, s) = (self.a.cos(), self.a.sin());
        let q = |l: f32, w: f32| (self.p.0 + c * l - s * w, self.p.1 + s * l + c * w);
        t.poly(&[q(10.0, 0.0), q(-7.0, 6.0), q(-7.0, -6.0)], Color32::WHITE);
        if self.moteur {
            t.poly(&[q(-7.0, 3.0), q(-16.0, 0.0), q(-7.0, -3.0)], rgb(255, 150, 40));
        }
        t.texte_g(10.0, 20.0, "Carburant", 14.0, Color32::WHITE);
        t.jauge(90.0, 14.0, 120.0, 12.0, self.carburant, rgb(255, 170, 40));
    }
    fn score(&self) -> i64 {
        self.passes
    }
    fn fini(&self) -> bool {
        self.mort
    }
    fn etat(&self) -> String {
        "Les points violets montrent où tu vas".into()
    }
}

// ---------------- Balle dans les anneaux ----------------

pub struct Anneaux {
    x: f32,
    y: f32,
    vy: f32,
    defile: f32,
    anneaux: Vec<(f32, f32, bool)>,
    score: i64,
    rates: u32,
}

impl Anneaux {
    pub fn new() -> Self {
        Anneaux { x: 150.0, y: 300.0, vy: -500.0, defile: 0.0, anneaux: vec![], score: 0, rates: 0 }
    }
}

impl Jeu for Anneaux {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let v = 160.0 + self.score as f32 * 2.0;
        self.defile += v * dt;
        let cible = if e.solo.ax() != 0.0 { self.x + e.solo.ax() * 200.0 * dt } else { e.souris.map(|s| s.x.clamp(60.0, 300.0)).unwrap_or(self.x) };
        self.x += (cible - self.x).clamp(-200.0 * dt, 200.0 * dt);
        self.x = self.x.clamp(40.0, 320.0);
        self.vy += 900.0 * dt;
        self.y += self.vy * dt;
        if self.y > 360.0 {
            self.y = 360.0;
            self.vy = -560.0;
        }
        if self.anneaux.last().map(|a| a.0 - self.defile < L).unwrap_or(true) {
            let x = self.anneaux.last().map(|a| a.0).unwrap_or(self.defile + 400.0) + entre(180.0, 300.0);
            self.anneaux.push((x, entre(140.0, 300.0), false));
        }
        let x_monde = self.defile + self.x;
        let (bx, by) = (x_monde, self.y);
        for a in &mut self.anneaux {
            if !a.2 && (a.0 - bx).abs() < 8.0 {
                a.2 = true;
                if (a.1 - by).abs() < 22.0 {
                    self.score += 1;
                } else {
                    self.rates += 1;
                }
            }
        }
        self.anneaux.retain(|a| a.0 > self.defile - 50.0);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(255, 240, 220));
        t.rect(0.0, 372.0, L, 28.0, rgb(200, 120, 80));
        for a in &self.anneaux {
            let x = a.0 - self.defile;
            let c = if a.2 { gris(170) } else { rgb(255, 120, 40) };
            t.cercle(x, a.1, 28.0, 4.0, c);
            t.trait_(x, a.1 + 28.0, x, 372.0, 2.0, gris(120));
        }
        t.rond(self.x, self.y, 12.0, rgb(240, 110, 40));
        t.trait_(self.x - 12.0, self.y, self.x + 12.0, self.y, 1.0, Color32::BLACK);
        t.texte(320.0, 20.0, &format!("Ratés {}/5", self.rates), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.rates >= 5
    }
}

// ---------------- Boules de neige ----------------

struct Enfant {
    x: f32,
    y: f32,
    vie: u32,
    equipe: u8,
    recharge: f32,
    but: (f32, f32),
}

pub struct BoulesNeige {
    enfants: Vec<Enfant>,
    boules: Vec<(f32, f32, f32, f32, f32, u8)>,
    charge: f32,
    manches: [u32; 2],
    pause: f32,
    forts: Vec<(f32, f32)>,
}

impl BoulesNeige {
    pub fn new() -> Self {
        let mut b = BoulesNeige { enfants: vec![], boules: vec![], charge: 0.0, manches: [0; 2], pause: 0.0, forts: vec![] };
        b.manche();
        b
    }
    fn manche(&mut self) {
        self.enfants.clear();
        for k in 0..3 {
            self.enfants.push(Enfant { x: 80.0, y: 100.0 + k as f32 * 100.0, vie: 3, equipe: 0, recharge: 1.0, but: (80.0, 200.0) });
        }
        for k in 0..3 {
            self.enfants.push(Enfant { x: 560.0, y: 100.0 + k as f32 * 100.0, vie: 3, equipe: 1, recharge: 1.0, but: (560.0, 200.0) });
        }
        self.forts = (0..6).map(|k| (if k < 3 { 180.0 } else { 460.0 }, 80.0 + (k % 3) as f32 * 120.0)).collect();
        self.boules.clear();
    }
}

impl Jeu for BoulesNeige {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.manche();
            }
            return;
        }
        // moi = enfant 0
        if self.enfants[0].vie > 0 {
            let m = e.solo;
            self.enfants[0].x = (self.enfants[0].x + m.ax() * 180.0 * dt).clamp(15.0, 300.0);
            self.enfants[0].y = (self.enfants[0].y + m.ay() * 180.0 * dt).clamp(15.0, H - 15.0);
            if e.tenu {
                self.charge = (self.charge + dt).min(1.0);
            } else if self.charge > 0.0 {
                if let Some(s) = e.souris {
                    let (x, y) = (self.enfants[0].x, self.enfants[0].y);
                    let (dx, dy) = (s.x - x, s.y - y);
                    let n = (dx * dx + dy * dy).sqrt().max(1.0);
                    let v = 250.0 + 300.0 * self.charge;
                    self.boules.push((x, y, dx / n * v, dy / n * v, 1.6, 0));
                }
                self.charge = 0.0;
            }
        }
        let positions: Vec<(f32, f32, u8, bool)> = self.enfants.iter().map(|c| (c.x, c.y, c.equipe, c.vie > 0)).collect();
        for (k, c) in self.enfants.iter_mut().enumerate() {
            if k == 0 || c.vie == 0 {
                continue;
            }
            c.recharge -= dt;
            if dist((c.x, c.y), c.but) < 5.0 || rnd() < dt * 0.3 {
                let (xmin, xmax) = if c.equipe == 0 { (20.0, 290.0) } else { (350.0, 620.0) };
                c.but = (entre(xmin, xmax), entre(20.0, H - 20.0));
            }
            let (dx, dy) = (c.but.0 - c.x, c.but.1 - c.y);
            let n = (dx * dx + dy * dy).sqrt().max(1.0);
            c.x += dx / n * 110.0 * dt;
            c.y += dy / n * 110.0 * dt;
            if c.recharge <= 0.0 {
                let cibles: Vec<&(f32, f32, u8, bool)> = positions.iter().filter(|p| p.2 != c.equipe && p.3).collect();
                if !cibles.is_empty() {
                    let cible = cibles[de(cibles.len())];
                    let (dx, dy) = (cible.0 - c.x + entre(-30.0, 30.0), cible.1 - c.y + entre(-30.0, 30.0));
                    let n = (dx * dx + dy * dy).sqrt().max(1.0);
                    self.boules.push((c.x, c.y, dx / n * 380.0, dy / n * 380.0, 1.6, c.equipe));
                }
                c.recharge = entre(1.2, 2.5);
            }
        }
        for b in &mut self.boules {
            b.0 += b.2 * dt;
            b.1 += b.3 * dt;
            b.4 -= dt;
            if self.forts.iter().any(|f| dans(b.0, b.1, f.0 - 12.0, f.1 - 30.0, 24.0, 60.0)) {
                b.4 = 0.0;
            }
            for c in &mut self.enfants {
                if b.4 > 0.0 && c.vie > 0 && c.equipe != b.5 && dist((b.0, b.1), (c.x, c.y)) < 14.0 {
                    c.vie -= 1;
                    b.4 = 0.0;
                }
            }
        }
        self.boules.retain(|b| b.4 > 0.0 && b.0 > -10.0 && b.0 < L + 10.0);
        for eq in 0..2u8 {
            if self.enfants.iter().filter(|c| c.equipe == eq).all(|c| c.vie == 0) {
                self.manches[1 - eq as usize] += 1;
                self.pause = 2.0;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(240, 248, 255));
        t.trait_(320.0, 0.0, 320.0, H, 2.0, rgb(180, 200, 230));
        for f in &self.forts {
            t.rect_rond(f.0 - 12.0, f.1 - 30.0, 24.0, 60.0, 10.0, rgb(210, 230, 250));
        }
        let couleurs = [rgb(230, 60, 90), rgb(60, 120, 230)];
        for (k, c) in self.enfants.iter().enumerate() {
            if c.vie == 0 {
                t.texte(c.x, c.y, "☃", 20.0, gris(150));
                continue;
            }
            t.rond(c.x, c.y, 11.0, couleurs[c.equipe as usize]);
            t.rond(c.x, c.y - 9.0, 6.0, rgb(250, 210, 170));
            for v in 0..c.vie {
                t.rond(c.x - 8.0 + v as f32 * 8.0, c.y + 18.0, 2.5, couleurs[c.equipe as usize]);
            }
            if k == 0 {
                t.cercle(c.x, c.y, 16.0, 2.0, rgb(255, 200, 0));
                if self.charge > 0.0 {
                    t.jauge(c.x - 15.0, c.y - 26.0, 30.0, 4.0, self.charge, rgb(80, 160, 255));
                }
            }
        }
        for b in &self.boules {
            t.rond(b.0, b.1, 5.0, Color32::WHITE);
            t.cercle(b.0, b.1, 5.0, 1.0, gris(170));
        }
        t.texte(320.0, 16.0, &format!("Rouges {} - {} Bleus (premier à 3)", self.manches[0], self.manches[1]), 15.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.manches[0] as i64
    }
    fn fini(&self) -> bool {
        self.manches[0] >= 3 || self.manches[1] >= 3
    }
}
