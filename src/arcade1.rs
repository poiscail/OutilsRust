//! Salle d'arcade, jeux 1 : casse-briques vivant, vaisseau et boss, gravité inversée, saut sur les nuages,
//! pong à quatre, air hockey, flipper, bulles, tir à l'arc, couteaux, ninja des fruits, stock-car.
use crate::arcade::*;
use eframe::egui::{Color32, Key};
use std::f32::consts::{PI, TAU};

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🧱 Briques vivantes", aide: "Casse-briques où les briques cassées repoussent. Souris ou flèches, clic ou Espace pour lancer.", creer: || Box::new(BriquesVivantes::new()) },
        Def { nom: "🚀 Vaisseau et boss", aide: "Tir vertical : déplace-toi avec les flèches, ça tire tout seul. Un boss arrive toutes les 25 victoires.", creer: || Box::new(Vaisseau::new()) },
        Def { nom: "🙃 Gravité inversée", aide: "Ça avance tout seul. Espace (ou clic) pour passer du sol au plafond. Évite les trous et les pics.", creer: || Box::new(Gravite::new()) },
        Def { nom: "☁ Saut sur les nuages", aide: "Monte le plus haut possible en rebondissant de nuage en nuage. Flèches ou souris.", creer: || Box::new(Nuages::new()) },
        Def { nom: "🏓 Pong à quatre", aide: "Gauche Z/S, droite ↑/↓, haut G/H, bas K/L. Une raquette que personne ne touche joue toute seule.", creer: || Box::new(Pong4::new()) },
        Def { nom: "🏒 Air hockey", aide: "Joueur 1 à la souris (ou ZQSD), joueur 2 aux flèches, sinon l'ordi. Premier à 7.", creer: || Box::new(AirHockey::new()) },
        Def { nom: "📌 Flipper", aide: "Q/← flipper gauche, D/→ flipper droit, Espace pour lancer. T change de table (3 tables).", creer: || Box::new(Flipper::new()) },
        Def { nom: "🫧 Bulles", aide: "Vise à la souris, clique pour tirer. 3 bulles de la même couleur éclatent.", creer: || Box::new(Bulles::new()) },
        Def { nom: "🏹 Tir à l'arc", aide: "Clique et garde appuyé pour bander l'arc vers la souris, relâche pour tirer. Attention au vent !", creer: || Box::new(Arc::new()) },
        Def { nom: "🔪 Couteaux", aide: "Clic ou Espace pour lancer un couteau dans la bûche qui tourne. Ne touche pas les autres couteaux.", creer: || Box::new(Couteaux::new()) },
        Def { nom: "🍉 Ninja des fruits", aide: "Garde le clic et glisse pour trancher les fruits. Pas les bombes !", creer: || Box::new(NinjaFruits::new()) },
        Def { nom: "💥 Stock-car", aide: "Flèches ou ZQSD : percute les autres voitures sur le côté, évite de te faire percuter.", creer: || Box::new(StockCar::new()) },
    ]
}

// ---------------- Briques vivantes ----------------

struct Brique {
    x: f32,
    y: f32,
    vie: u8,
    repousse: f32,
}

pub struct BriquesVivantes {
    b: (f32, f32),
    v: (f32, f32),
    raq: f32,
    briques: Vec<Brique>,
    vies: u32,
    score: i64,
    lancee: bool,
}

impl BriquesVivantes {
    pub fn new() -> Self {
        let mut briques = vec![];
        for r in 0..6 {
            for c in 0..10 {
                briques.push(Brique { x: 20.0 + c as f32 * 60.0, y: 40.0 + r as f32 * 22.0, vie: if r < 2 { 2 } else { 1 }, repousse: 0.0 });
            }
        }
        BriquesVivantes { b: (320.0, 360.0), v: (170.0, -280.0), raq: 320.0, briques, vies: 3, score: 0, lancee: false }
    }
}

impl Jeu for BriquesVivantes {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(s) = e.souris {
            if e.solo.ax() == 0.0 {
                self.raq = s.x;
            }
        }
        self.raq = (self.raq + e.solo.ax() * 420.0 * dt).clamp(50.0, L - 50.0);
        for br in &mut self.briques {
            if br.vie == 0 {
                br.repousse -= dt;
                if br.repousse <= 0.0 && dist(self.b, (br.x + 27.0, br.y + 9.0)) > 50.0 {
                    br.vie = 1;
                }
            }
        }
        if !self.lancee {
            self.b = (self.raq, 360.0);
            if e.clic || e.solo.action() {
                self.lancee = true;
            }
            return;
        }
        for _ in 0..4 {
            let d = dt / 4.0;
            let (ox, oy) = self.b;
            self.b.0 += self.v.0 * d;
            self.b.1 += self.v.1 * d;
            if self.b.0 < 6.0 || self.b.0 > L - 6.0 {
                self.v.0 = -self.v.0;
                self.b.0 = self.b.0.clamp(6.0, L - 6.0);
            }
            if self.b.1 < 6.0 {
                self.v.1 = self.v.1.abs();
            }
            if self.b.1 > 366.0 && self.b.1 < 380.0 && (self.b.0 - self.raq).abs() < 52.0 && self.v.1 > 0.0 {
                self.v.1 = -self.v.1.abs();
                self.v.0 = (self.b.0 - self.raq) * 6.5;
            }
            for br in &mut self.briques {
                if br.vie > 0 && dans(self.b.0, self.b.1, br.x - 6.0, br.y - 6.0, 66.0, 30.0) {
                    if ox < br.x - 6.0 || ox > br.x + 60.0 {
                        self.v.0 = -self.v.0;
                    } else {
                        self.v.1 = -self.v.1;
                    }
                    br.vie -= 1;
                    if br.vie == 0 {
                        br.repousse = entre(8.0, 16.0);
                    }
                    self.score += 10;
                    self.v.0 *= 1.005;
                    self.v.1 *= 1.005;
                    self.b = (ox, oy);
                    break;
                }
            }
            if self.b.1 > H + 10.0 {
                self.vies = self.vies.saturating_sub(1);
                self.lancee = false;
                self.v = (170.0, -280.0);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(18, 14, 30));
        for (k, br) in self.briques.iter().enumerate() {
            if br.vie > 0 {
                let c = [rgb(255, 90, 120), rgb(255, 170, 60), rgb(250, 230, 80), rgb(110, 220, 120), rgb(80, 170, 255), rgb(190, 120, 255)][(k / 10) % 6];
                let c = if br.vie > 1 { c } else { c.linear_multiply(0.75) };
                t.rect_rond(br.x, br.y, 54.0, 18.0, 3.0, c);
            } else if br.repousse < 2.0 {
                t.cadre(br.x, br.y, 54.0, 18.0, 1.0, gris(90));
            }
        }
        t.rect_rond(self.raq - 50.0, 372.0, 100.0, 10.0, 5.0, rgb(255, 95, 162));
        t.rond(self.b.0, self.b.1, 6.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
    fn etat(&self) -> String {
        format!("❤ {}", self.vies)
    }
}

// ---------------- Vaisseau et boss ----------------

struct Tir {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

struct Ennemi {
    x: f32,
    y: f32,
    t: f32,
    pv: i32,
}

pub struct Vaisseau {
    x: f32,
    y: f32,
    tirs: Vec<Tir>,
    balles: Vec<Tir>,
    ennemis: Vec<Ennemi>,
    boss: Option<Ennemi>,
    cadence: f32,
    apparition: f32,
    tues: u32,
    vies: u32,
    invincible: f32,
    score: i64,
    temps: f32,
    niveau: u32,
}

impl Vaisseau {
    pub fn new() -> Self {
        Vaisseau { x: 320.0, y: 350.0, tirs: vec![], balles: vec![], ennemis: vec![], boss: None, cadence: 0.0, apparition: 1.0, tues: 0, vies: 3, invincible: 0.0, score: 0, temps: 0.0, niveau: 1 }
    }
    fn touche(&mut self) {
        if self.invincible <= 0.0 {
            self.vies = self.vies.saturating_sub(1);
            self.invincible = 1.5;
        }
    }
}

impl Jeu for Vaisseau {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.invincible -= dt;
        self.x = (self.x + e.solo.ax() * 300.0 * dt).clamp(15.0, L - 15.0);
        self.y = (self.y + e.solo.ay() * 300.0 * dt).clamp(40.0, H - 15.0);
        if let (Some(s), true) = (e.souris, e.tenu) {
            self.x += (s.x - self.x) * (dt * 10.0).min(1.0);
            self.y += (s.y - self.y) * (dt * 10.0).min(1.0);
        }
        self.cadence -= dt;
        if self.cadence <= 0.0 {
            self.cadence = 0.15;
            self.tirs.push(Tir { x: self.x - 8.0, y: self.y - 12.0, vx: 0.0, vy: -520.0 });
            self.tirs.push(Tir { x: self.x + 8.0, y: self.y - 12.0, vx: 0.0, vy: -520.0 });
        }
        for t in self.tirs.iter_mut().chain(self.balles.iter_mut()) {
            t.x += t.vx * dt;
            t.y += t.vy * dt;
        }
        self.tirs.retain(|t| t.y > -10.0);
        self.balles.retain(|t| t.y < H + 10.0 && t.y > -10.0 && t.x > -10.0 && t.x < L + 10.0);
        // apparitions
        if self.boss.is_none() {
            self.apparition -= dt;
            if self.apparition <= 0.0 {
                self.apparition = (1.1 - self.niveau as f32 * 0.1).max(0.35);
                self.ennemis.push(Ennemi { x: entre(30.0, L - 30.0), y: -20.0, t: entre(0.0, 6.0), pv: 2 + self.niveau as i32 / 2 });
            }
            if self.tues >= 25 {
                self.tues = 0;
                self.boss = Some(Ennemi { x: 320.0, y: -60.0, t: 0.0, pv: 50 + 25 * self.niveau as i32 });
            }
        }
        let (px, py) = (self.x, self.y);
        let mut nouvelles = vec![];
        for en in &mut self.ennemis {
            en.t += dt;
            en.y += 70.0 * dt;
            en.x += (en.t * 2.0).sin() * 80.0 * dt;
            if rnd() < dt * 0.4 {
                let (dx, dy) = (px - en.x, py - en.y);
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                nouvelles.push(Tir { x: en.x, y: en.y, vx: dx / n * 200.0, vy: dy / n * 200.0 });
            }
        }
        if let Some(b) = &mut self.boss {
            b.t += dt;
            b.y = b.y.max(-60.0) + (70.0 - b.y).max(0.0) * dt;
            b.x = 320.0 + (b.t * 0.8).sin() * 220.0;
            if (b.t * 10.0) as i32 % 12 == 0 && ((b.t - dt) * 10.0) as i32 % 12 != 0 {
                for k in 0..9 {
                    let a = PI / 2.0 + (k as f32 - 4.0) * 0.18 + (b.t).sin() * 0.3;
                    nouvelles.push(Tir { x: b.x, y: b.y + 30.0, vx: a.cos() * 170.0, vy: a.sin() * 170.0 });
                }
            }
        }
        self.balles.extend(nouvelles);
        // touches
        let mut points = 0;
        let mut tues = 0;
        for t in &mut self.tirs {
            for en in &mut self.ennemis {
                if en.pv > 0 && dist((t.x, t.y), (en.x, en.y)) < 16.0 {
                    en.pv -= 1;
                    t.y = -100.0;
                    if en.pv == 0 {
                        points += 10;
                        tues += 1;
                    }
                }
            }
            if let Some(b) = &mut self.boss {
                if (t.x - b.x).abs() < 60.0 && (t.y - b.y).abs() < 30.0 {
                    b.pv -= 1;
                    t.y = -100.0;
                }
            }
        }
        self.score += points;
        self.tues += tues;
        if self.boss.as_ref().is_some_and(|b| b.pv <= 0) {
            self.boss = None;
            self.score += 500;
            self.niveau += 1;
            self.balles.clear();
        }
        let mut touche = false;
        self.ennemis.retain(|en| {
            if dist((en.x, en.y), (px, py)) < 22.0 {
                touche = true;
                return false;
            }
            en.pv > 0 && en.y < H + 20.0
        });
        self.balles.retain(|b| {
            if dist((b.x, b.y), (px, py)) < 9.0 {
                touche = true;
                return false;
            }
            true
        });
        if touche {
            self.touche();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(6, 6, 22));
        for k in 0..60 {
            let x = (k * 97 % 640) as f32;
            let y = ((k * 53) as f32 + self.temps * (20.0 + (k % 3) as f32 * 30.0)) % H;
            t.rond(x, y, 1.0 + (k % 2) as f32, gris(120 + (k % 3) as u8 * 40));
        }
        for tir in &self.tirs {
            t.rect(tir.x - 1.5, tir.y - 6.0, 3.0, 10.0, rgb(120, 230, 255));
        }
        for b in &self.balles {
            t.rond(b.x, b.y, 4.0, rgb(255, 120, 80));
        }
        for en in &self.ennemis {
            t.poly(&[(en.x - 14.0, en.y - 8.0), (en.x + 14.0, en.y - 8.0), (en.x, en.y + 12.0)], rgb(200, 80, 220));
        }
        if let Some(b) = &self.boss {
            t.rect_rond(b.x - 60.0, b.y - 25.0, 120.0, 50.0, 14.0, rgb(160, 40, 60));
            t.rond(b.x - 25.0, b.y, 8.0, rgb(255, 230, 0));
            t.rond(b.x + 25.0, b.y, 8.0, rgb(255, 230, 0));
            t.jauge(170.0, 8.0, 300.0, 8.0, b.pv as f32 / (50.0 + 25.0 * self.niveau as f32), rgb(255, 60, 60));
        }
        if self.invincible <= 0.0 || (self.temps * 12.0) as i32 % 2 == 0 {
            t.poly(&[(self.x, self.y - 16.0), (self.x + 13.0, self.y + 12.0), (self.x - 13.0, self.y + 12.0)], rgb(120, 255, 180));
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
    fn etat(&self) -> String {
        format!("❤ {} · niveau {}{}", self.vies, self.niveau, if self.boss.is_some() { " · BOSS !" } else { "" })
    }
}

// ---------------- Gravité inversée ----------------

pub struct Gravite {
    defile: f32,
    vitesse: f32,
    y: f32,
    vy: f32,
    haut: bool,
    /// Morceaux de 80 px : (sol, plafond, pic au sol, pic au plafond).
    morceaux: Vec<(bool, bool, bool, bool)>,
    mort: bool,
}

const MORCEAU: f32 = 80.0;

impl Gravite {
    pub fn new() -> Self {
        let mut g = Gravite { defile: 0.0, vitesse: 220.0, y: H - 50.0, vy: 0.0, haut: false, morceaux: vec![(true, true, false, false); 10], mort: false };
        g.generer();
        g
    }
    fn generer(&mut self) {
        while (self.morceaux.len() as f32) * MORCEAU < self.defile + L + 200.0 {
            let mut sol = rnd() < 0.72;
            let plafond = rnd() < 0.72;
            if !sol && !plafond {
                sol = true;
            }
            self.morceaux.push((sol, plafond, sol && rnd() < 0.15, plafond && rnd() < 0.15));
        }
    }
    fn ici(&self) -> (bool, bool, bool, bool) {
        let x = self.defile + 120.0;
        let k = (x / MORCEAU) as usize;
        self.morceaux.get(k).copied().unwrap_or((true, true, false, false))
    }
}

impl Jeu for Gravite {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.defile += self.vitesse * dt;
        self.vitesse += 4.0 * dt;
        self.generer();
        let (sol, plafond, pic_sol, pic_plafond) = self.ici();
        let au_sol = !self.haut && sol && self.y >= H - 51.0;
        let au_plafond = self.haut && plafond && self.y <= 51.0;
        if (e.solo.action() || e.clic || e.solo.appui[2] || e.solo.appui[3]) && (au_sol || au_plafond) {
            self.haut = !self.haut;
        }
        self.vy += if self.haut { -1500.0 } else { 1500.0 } * dt;
        self.y += self.vy * dt;
        if !self.haut && sol && self.y > H - 50.0 && self.y < H - 30.0 {
            self.y = H - 50.0;
            self.vy = 0.0;
            if pic_sol {
                self.mort = true;
            }
        }
        if self.haut && plafond && self.y < 50.0 && self.y > 30.0 {
            self.y = 50.0;
            self.vy = 0.0;
            if pic_plafond {
                self.mort = true;
            }
        }
        if self.y > H + 30.0 || self.y < -30.0 {
            self.mort = true;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(20, 24, 44));
        let debut = (self.defile / MORCEAU) as usize;
        for k in debut..debut + 10 {
            let Some(&(sol, plafond, ps, pp)) = self.morceaux.get(k) else { continue };
            let x = k as f32 * MORCEAU - self.defile;
            if sol {
                t.rect(x, H - 40.0, MORCEAU, 40.0, rgb(70, 200, 160));
                if ps {
                    for i in 0..4 {
                        let px = x + 10.0 + i as f32 * 18.0;
                        t.poly(&[(px, H - 40.0), (px + 9.0, H - 58.0), (px + 18.0, H - 40.0)], rgb(255, 80, 80));
                    }
                }
            }
            if plafond {
                t.rect(x, 0.0, MORCEAU, 40.0, rgb(120, 140, 255));
                if pp {
                    for i in 0..4 {
                        let px = x + 10.0 + i as f32 * 18.0;
                        t.poly(&[(px, 40.0), (px + 18.0, 40.0), (px + 9.0, 58.0)], rgb(255, 80, 80));
                    }
                }
            }
        }
        let c = if self.haut { rgb(255, 200, 90) } else { rgb(255, 120, 200) };
        t.rect_rond(110.0, self.y - 10.0, 20.0, 20.0, 4.0, c);
        let oy = if self.haut { -4.0 } else { 4.0 };
        t.rond(124.0, self.y - oy, 3.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        (self.defile / 10.0) as i64
    }
    fn fini(&self) -> bool {
        self.mort
    }
}

// ---------------- Saut sur les nuages ----------------

struct Nuage {
    x: f32,
    y: f32,
    sorte: u8, // 0 normal, 1 fragile, 2 qui bouge
    vx: f32,
    casse: bool,
}

pub struct Nuages {
    x: f32,
    y: f32,
    vy: f32,
    camera: f32,
    nuages: Vec<Nuage>,
    plus_haut: f32,
}

impl Nuages {
    pub fn new() -> Self {
        let mut n = Nuages { x: 320.0, y: 300.0, vy: -600.0, camera: 0.0, nuages: vec![], plus_haut: 0.0 };
        n.nuages.push(Nuage { x: 320.0, y: 360.0, sorte: 0, vx: 0.0, casse: false });
        let mut y = 290.0;
        while y > -400.0 {
            n.nuages.push(Nuage { x: entre(40.0, L - 40.0), y, sorte: 0, vx: 0.0, casse: false });
            y -= 70.0;
        }
        n
    }
}

impl Jeu for Nuages {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if e.solo.ax() != 0.0 {
            self.x += e.solo.ax() * 340.0 * dt;
        } else if let Some(s) = e.souris {
            self.x += (s.x - self.x).clamp(-340.0 * dt, 340.0 * dt);
        }
        self.x = self.x.rem_euclid(L);
        self.vy += 1200.0 * dt;
        let avant = self.y;
        self.y += self.vy * dt;
        if self.vy > 0.0 {
            for n in &mut self.nuages {
                if !n.casse && avant <= n.y - 10.0 && self.y >= n.y - 10.0 && (self.x - n.x).abs() < 42.0 {
                    self.vy = -640.0;
                    if n.sorte == 1 {
                        n.casse = true;
                    }
                    break;
                }
            }
        }
        for n in &mut self.nuages {
            if n.sorte == 2 {
                n.x += n.vx * dt;
                if n.x < 40.0 || n.x > L - 40.0 {
                    n.vx = -n.vx;
                }
            }
        }
        // la caméra suit vers le haut
        let cible = self.y - 160.0;
        if cible < self.camera {
            self.camera = cible;
        }
        self.plus_haut = self.plus_haut.max(-self.camera);
        let bas = self.camera + H;
        self.nuages.retain(|n| n.y < bas + 40.0);
        let mut haut = self.nuages.iter().map(|n| n.y).fold(f32::MAX, f32::min);
        let difficulte = (self.plus_haut / 3000.0).min(1.0);
        while haut > self.camera - 200.0 {
            haut -= entre(60.0, 80.0 + 40.0 * difficulte);
            let r = rnd();
            let sorte = if r < 0.15 + 0.2 * difficulte { 1 } else if r < 0.3 + 0.3 * difficulte { 2 } else { 0 };
            self.nuages.push(Nuage { x: entre(40.0, L - 40.0), y: haut, sorte, vx: entre(-90.0, 90.0), casse: false });
        }
    }
    fn dessiner(&self, t: &Toile) {
        let h = (self.plus_haut / 8000.0).min(1.0);
        t.fond(Color32::from_rgb((120.0 * (1.0 - h)) as u8 + 10, (190.0 * (1.0 - h)) as u8 + 10, (255.0 * (1.0 - h * 0.7)) as u8));
        for n in &self.nuages {
            if n.casse {
                continue;
            }
            let y = n.y - self.camera;
            let c = match n.sorte {
                1 => rgb(220, 220, 220),
                2 => rgb(255, 240, 200),
                _ => Color32::WHITE,
            };
            t.rond(n.x - 22.0, y, 12.0, c);
            t.rond(n.x, y - 6.0, 16.0, c);
            t.rond(n.x + 22.0, y, 12.0, c);
            if n.sorte == 1 {
                t.trait_(n.x - 10.0, y - 10.0, n.x + 6.0, y + 6.0, 1.5, gris(150));
            }
        }
        let y = self.y - self.camera;
        t.rond(self.x, y, 12.0, rgb(255, 140, 60));
        t.rond(self.x + 4.0, y - 3.0, 3.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        (self.plus_haut / 10.0) as i64
    }
    fn fini(&self) -> bool {
        self.y - self.camera > H + 20.0
    }
}

// ---------------- Pong à quatre ----------------

pub struct Pong4 {
    b: (f32, f32),
    v: (f32, f32),
    raq: [f32; 4],
    vies: [u32; 4],
    humain: [bool; 4],
    echanges: i64,
}

const PX: f32 = 120.0;

impl Pong4 {
    pub fn new() -> Self {
        let a = entre(0.0, TAU);
        Pong4 { b: (320.0, 200.0), v: (a.cos() * 220.0, a.sin() * 220.0), raq: [200.0, 200.0, 320.0, 320.0], vies: [3; 4], humain: [false; 4], echanges: 0 }
    }
    fn relancer(&mut self) {
        let a = entre(0.0, TAU);
        self.b = (320.0, 200.0);
        self.v = (a.cos() * 220.0, a.sin() * 220.0);
    }
}

impl Jeu for Pong4 {
    fn maj(&mut self, dt: f32, e: &Entree) {
        // 0 gauche (y), 1 droite (y), 2 haut (x), 3 bas (x)
        let cmd = [
            e.j1.ay(),
            e.j2.ay(),
            (e.tient(Key::H) as i32 - e.tient(Key::G) as i32) as f32,
            (e.tient(Key::L) as i32 - e.tient(Key::K) as i32) as f32,
        ];
        for k in 0..4 {
            if cmd[k] != 0.0 {
                self.humain[k] = true;
            }
            let cible = if k < 2 { self.b.1 } else { self.b.0 };
            let d = if self.humain[k] { cmd[k] * 320.0 } else { (cible - self.raq[k]).clamp(-200.0, 200.0) * 1.6 };
            let (min, max) = if k < 2 { (35.0, H - 35.0) } else { (PX + 35.0, PX + 400.0 - 35.0) };
            self.raq[k] = (self.raq[k] + d * dt).clamp(min, max);
        }
        self.b.0 += self.v.0 * dt;
        self.b.1 += self.v.1 * dt;
        let r = 7.0;
        // côtés : (vertical?, position de la ligne, sens de rebond)
        let mut perdu = None;
        if self.b.0 < PX + 12.0 + r && self.v.0 < 0.0 {
            if self.vies[0] == 0 || (self.b.1 - self.raq[0]).abs() < 38.0 {
                self.v.0 = self.v.0.abs() * 1.04;
                self.v.1 += (self.b.1 - self.raq[0]) * 3.0 * (self.vies[0] > 0) as i32 as f32;
                self.echanges += 1;
            } else if self.b.0 < PX {
                perdu = Some(0);
            }
        }
        if self.b.0 > PX + 400.0 - 12.0 - r && self.v.0 > 0.0 {
            if self.vies[1] == 0 || (self.b.1 - self.raq[1]).abs() < 38.0 {
                self.v.0 = -self.v.0.abs() * 1.04;
                self.v.1 += (self.b.1 - self.raq[1]) * 3.0 * (self.vies[1] > 0) as i32 as f32;
                self.echanges += 1;
            } else if self.b.0 > PX + 400.0 {
                perdu = Some(1);
            }
        }
        if self.b.1 < 12.0 + r && self.v.1 < 0.0 {
            if self.vies[2] == 0 || (self.b.0 - self.raq[2]).abs() < 38.0 {
                self.v.1 = self.v.1.abs() * 1.04;
                self.v.0 += (self.b.0 - self.raq[2]) * 3.0 * (self.vies[2] > 0) as i32 as f32;
                self.echanges += 1;
            } else if self.b.1 < 0.0 {
                perdu = Some(2);
            }
        }
        if self.b.1 > H - 12.0 - r && self.v.1 > 0.0 {
            if self.vies[3] == 0 || (self.b.0 - self.raq[3]).abs() < 38.0 {
                self.v.1 = -self.v.1.abs() * 1.04;
                self.v.0 += (self.b.0 - self.raq[3]) * 3.0 * (self.vies[3] > 0) as i32 as f32;
                self.echanges += 1;
            } else if self.b.1 > H {
                perdu = Some(3);
            }
        }
        let n = (self.v.0 * self.v.0 + self.v.1 * self.v.1).sqrt();
        if n > 650.0 {
            self.v.0 *= 650.0 / n;
            self.v.1 *= 650.0 / n;
        }
        if let Some(k) = perdu {
            self.vies[k] = self.vies[k].saturating_sub(1);
            self.relancer();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(10, 10, 16));
        t.rect(PX, 0.0, 400.0, 400.0, rgb(18, 30, 26));
        let couleurs = [rgb(255, 100, 140), rgb(90, 180, 255), rgb(255, 210, 80), rgb(120, 230, 120)];
        for k in 0..4 {
            let c = couleurs[k];
            if self.vies[k] == 0 {
                match k {
                    0 => t.rect(PX, 0.0, 12.0, H, gris(90)),
                    1 => t.rect(PX + 388.0, 0.0, 12.0, H, gris(90)),
                    2 => t.rect(PX, 0.0, 400.0, 12.0, gris(90)),
                    _ => t.rect(PX, H - 12.0, 400.0, 12.0, gris(90)),
                }
                continue;
            }
            match k {
                0 => t.rect_rond(PX, self.raq[0] - 35.0, 12.0, 70.0, 4.0, c),
                1 => t.rect_rond(PX + 388.0, self.raq[1] - 35.0, 12.0, 70.0, 4.0, c),
                2 => t.rect_rond(self.raq[2] - 35.0, 0.0, 70.0, 12.0, 4.0, c),
                _ => t.rect_rond(self.raq[3] - 35.0, H - 12.0, 70.0, 12.0, 4.0, c),
            }
        }
        let noms = ["Gauche Z/S", "Droite ↑/↓", "Haut G/H", "Bas K/L"];
        for k in 0..4 {
            let txt = format!("{} {}{}", noms[k], "❤".repeat(self.vies[k] as usize), if self.humain[k] { "" } else { " (ordi)" });
            let (x, y) = [(10.0, 20.0), (530.0, 20.0), (10.0, 360.0), (530.0, 360.0)][k];
            t.texte_g(x, y, &txt, 12.0, couleurs[k]);
        }
        t.rond(self.b.0, self.b.1, 7.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.echanges
    }
    fn fini(&self) -> bool {
        self.vies.iter().filter(|v| **v > 0).count() <= 1
    }
    fn etat(&self) -> String {
        format!("{} échanges", self.echanges)
    }
}

// ---------------- Air hockey ----------------

pub struct AirHockey {
    p: (f32, f32),
    pv: (f32, f32),
    m1: (f32, f32),
    m2: (f32, f32),
    v1: (f32, f32),
    v2: (f32, f32),
    buts: [u32; 2],
    j2_humain: bool,
}

impl AirHockey {
    pub fn new() -> Self {
        AirHockey { p: (320.0, 200.0), pv: (0.0, 0.0), m1: (80.0, 200.0), m2: (560.0, 200.0), v1: (0.0, 0.0), v2: (0.0, 0.0), buts: [0, 0], j2_humain: false }
    }
    fn choc(p: &mut (f32, f32), pv: &mut (f32, f32), m: (f32, f32), mv: (f32, f32)) {
        let d = dist(*p, m);
        if d < 40.0 && d > 0.01 {
            let n = ((p.0 - m.0) / d, (p.1 - m.1) / d);
            p.0 = m.0 + n.0 * 40.0;
            p.1 = m.1 + n.1 * 40.0;
            let rel = (pv.0 - mv.0) * n.0 + (pv.1 - mv.1) * n.1;
            if rel < 0.0 {
                pv.0 -= 1.9 * rel * n.0;
                pv.1 -= 1.9 * rel * n.1;
            }
            pv.0 += mv.0 * 0.3;
            pv.1 += mv.1 * 0.3;
        }
    }
}

impl Jeu for AirHockey {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let dt = dt.max(0.001);
        let avant1 = self.m1;
        if let Some(s) = e.souris {
            if e.j1.ax() == 0.0 && e.j1.ay() == 0.0 {
                self.m1 = (s.x, s.y);
            }
        }
        self.m1.0 += e.j1.ax() * 400.0 * dt;
        self.m1.1 += e.j1.ay() * 400.0 * dt;
        self.m1 = (self.m1.0.clamp(25.0, 295.0), self.m1.1.clamp(25.0, H - 25.0));
        self.v1 = ((self.m1.0 - avant1.0) / dt, (self.m1.1 - avant1.1) / dt);
        let avant2 = self.m2;
        if e.j2.ax() != 0.0 || e.j2.ay() != 0.0 {
            self.j2_humain = true;
        }
        if self.j2_humain {
            self.m2.0 += e.j2.ax() * 400.0 * dt;
            self.m2.1 += e.j2.ay() * 400.0 * dt;
        } else {
            let cible = if self.p.0 > 320.0 { (self.p.0 + 22.0, self.p.1) } else { (560.0, 200.0 + (self.p.1 - 200.0) * 0.5) };
            self.m2.0 += (cible.0 - self.m2.0).clamp(-300.0 * dt, 300.0 * dt);
            self.m2.1 += (cible.1 - self.m2.1).clamp(-300.0 * dt, 300.0 * dt);
        }
        self.m2 = (self.m2.0.clamp(345.0, L - 25.0), self.m2.1.clamp(25.0, H - 25.0));
        self.v2 = ((self.m2.0 - avant2.0) / dt, (self.m2.1 - avant2.1) / dt);
        for _ in 0..4 {
            let d = dt / 4.0;
            self.p.0 += self.pv.0 * d;
            self.p.1 += self.pv.1 * d;
            Self::choc(&mut self.p, &mut self.pv, self.m1, self.v1);
            Self::choc(&mut self.p, &mut self.pv, self.m2, self.v2);
            if self.p.1 < 15.0 || self.p.1 > H - 15.0 {
                self.pv.1 = -self.pv.1;
                self.p.1 = self.p.1.clamp(15.0, H - 15.0);
            }
            let dans_but = (self.p.1 - 200.0).abs() < 60.0;
            if self.p.0 < 15.0 {
                if dans_but {
                    self.buts[1] += 1;
                    *self = AirHockey { buts: self.buts, j2_humain: self.j2_humain, p: (200.0, 200.0), ..AirHockey::new() };
                    return;
                }
                self.pv.0 = self.pv.0.abs();
            }
            if self.p.0 > L - 15.0 {
                if dans_but {
                    self.buts[0] += 1;
                    *self = AirHockey { buts: self.buts, j2_humain: self.j2_humain, p: (440.0, 200.0), ..AirHockey::new() };
                    return;
                }
                self.pv.0 = -self.pv.0.abs();
            }
        }
        self.pv.0 *= 0.996f32.powf(dt * 60.0);
        self.pv.1 *= 0.996f32.powf(dt * 60.0);
        let n = (self.pv.0 * self.pv.0 + self.pv.1 * self.pv.1).sqrt();
        if n > 900.0 {
            self.pv.0 *= 900.0 / n;
            self.pv.1 *= 900.0 / n;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(220, 235, 245));
        t.trait_(320.0, 0.0, 320.0, H, 3.0, rgb(200, 60, 60));
        t.cercle(320.0, 200.0, 50.0, 3.0, rgb(200, 60, 60));
        t.rect(0.0, 140.0, 6.0, 120.0, rgb(40, 40, 40));
        t.rect(L - 6.0, 140.0, 6.0, 120.0, rgb(40, 40, 40));
        t.rond(self.p.0, self.p.1, 15.0, rgb(30, 30, 30));
        t.rond(self.m1.0, self.m1.1, 25.0, rgb(230, 60, 90));
        t.rond(self.m1.0, self.m1.1, 10.0, rgb(150, 30, 50));
        t.rond(self.m2.0, self.m2.1, 25.0, rgb(50, 110, 230));
        t.rond(self.m2.0, self.m2.1, 10.0, rgb(30, 60, 150));
        t.texte(160.0, 25.0, &self.buts[0].to_string(), 30.0, rgb(230, 60, 90));
        t.texte(480.0, 25.0, &self.buts[1].to_string(), 30.0, rgb(50, 110, 230));
    }
    fn score(&self) -> i64 {
        self.buts[0] as i64
    }
    fn fini(&self) -> bool {
        self.buts[0] >= 7 || self.buts[1] >= 7
    }
    fn etat(&self) -> String {
        if self.fini() {
            if self.buts[0] >= 7 { "Le rouge gagne !".into() } else { "Le bleu gagne !".into() }
        } else {
            format!("{} - {}", self.buts[0], self.buts[1])
        }
    }
}

// ---------------- Flipper ----------------

pub struct Flipper {
    table: usize,
    b: (f32, f32),
    v: (f32, f32),
    en_jeu: bool,
    balles: u32,
    score: i64,
    ag: f32,
    ad: f32,
    eclair: Vec<f32>,
}

const PIV_G: (f32, f32) = (262.0, 362.0);
const PIV_D: (f32, f32) = (378.0, 362.0);
const LONG_F: f32 = 52.0;

fn bumpers(table: usize) -> Vec<(f32, f32, f32)> {
    match table {
        0 => vec![(270.0, 110.0, 20.0), (370.0, 110.0, 20.0), (320.0, 170.0, 22.0), (220.0, 230.0, 14.0), (420.0, 230.0, 14.0)],
        1 => vec![(320.0, 80.0, 16.0), (250.0, 140.0, 16.0), (390.0, 140.0, 16.0), (320.0, 200.0, 16.0), (210.0, 60.0, 12.0), (430.0, 60.0, 12.0), (320.0, 140.0, 10.0)],
        _ => vec![(230.0, 100.0, 24.0), (410.0, 100.0, 24.0), (320.0, 240.0, 12.0), (280.0, 190.0, 10.0), (360.0, 190.0, 10.0)],
    }
}

fn murs(table: usize) -> Vec<((f32, f32), (f32, f32))> {
    let mut m = vec![
        ((170.0, 40.0), (170.0, 300.0)),
        ((170.0, 300.0), PIV_G),
        ((470.0, 40.0), (470.0, 300.0)),
        ((470.0, 300.0), PIV_D),
        ((170.0, 40.0), (210.0, 5.0)),
        ((210.0, 5.0), (430.0, 5.0)),
        ((430.0, 5.0), (470.0, 40.0)),
    ];
    match table {
        1 => m.extend([((200.0, 260.0), (230.0, 300.0)), ((440.0, 260.0), (410.0, 300.0))]),
        2 => m.extend([((260.0, 50.0), (260.0, 80.0)), ((380.0, 50.0), (380.0, 80.0)), ((200.0, 200.0), (240.0, 280.0)), ((440.0, 200.0), (400.0, 280.0))]),
        _ => m.extend([((205.0, 250.0), (240.0, 310.0)), ((435.0, 250.0), (400.0, 310.0))]),
    }
    m
}

impl Flipper {
    pub fn new() -> Self {
        Flipper { table: 0, b: (320.0, 30.0), v: (0.0, 0.0), en_jeu: false, balles: 3, score: 0, ag: 0.5, ad: 0.5, eclair: vec![0.0; 8] }
    }
    fn bout(piv: (f32, f32), a: f32, gauche: bool) -> (f32, f32) {
        let s = if gauche { 1.0 } else { -1.0 };
        (piv.0 + s * a.cos() * LONG_F, piv.1 + a.sin() * LONG_F)
    }
    fn rebond(&mut self, a: (f32, f32), b: (f32, f32), elan: f32) -> bool {
        let p = self.b;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
        let c = (a.0 + t * dx, a.1 + t * dy);
        let d = dist(p, c);
        if d < 8.0 && d > 0.001 {
            let n = ((p.0 - c.0) / d, (p.1 - c.1) / d);
            self.b = (c.0 + n.0 * 8.0, c.1 + n.1 * 8.0);
            let vn = self.v.0 * n.0 + self.v.1 * n.1;
            if vn < 0.0 {
                self.v.0 -= 1.6 * vn * n.0;
                self.v.1 -= 1.6 * vn * n.1;
            }
            if elan > 0.0 {
                let f = elan * (0.4 + t);
                self.v.0 += n.0 * f;
                self.v.1 += n.1 * f;
            }
            return true;
        }
        false
    }
}

impl Jeu for Flipper {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.en_jeu {
            if e.appuie(Key::T) {
                self.table = (self.table + 1) % 3;
            }
            self.b = (450.0, 330.0);
            if e.solo.action() || e.clic {
                self.en_jeu = true;
                self.v = (entre(-40.0, -10.0), -900.0);
            }
            return;
        }
        let haut = -0.55;
        let bas = 0.5;
        let (ag0, ad0) = (self.ag, self.ad);
        self.ag = if e.solo.g || e.j1.g { (self.ag - 14.0 * dt).max(haut) } else { (self.ag + 8.0 * dt).min(bas) };
        self.ad = if e.solo.d || e.j1.d { (self.ad - 14.0 * dt).max(haut) } else { (self.ad + 8.0 * dt).min(bas) };
        let elan_g = if self.ag < ag0 { 420.0 } else { 0.0 };
        let elan_d = if self.ad < ad0 { 420.0 } else { 0.0 };
        let murs = murs(self.table);
        let bump = bumpers(self.table);
        for _ in 0..6 {
            let d = dt / 6.0;
            self.v.1 += 520.0 * d;
            self.b.0 += self.v.0 * d;
            self.b.1 += self.v.1 * d;
            for (a, b) in &murs {
                self.rebond(*a, *b, 0.0);
            }
            let bg = Self::bout(PIV_G, self.ag, true);
            let bd = Self::bout(PIV_D, self.ad, false);
            self.rebond(PIV_G, bg, elan_g);
            self.rebond(PIV_D, bd, elan_d);
            for (k, (x, y, r)) in bump.iter().enumerate() {
                let dd = dist(self.b, (*x, *y));
                if dd < r + 8.0 {
                    let n = ((self.b.0 - x) / dd, (self.b.1 - y) / dd);
                    self.b = (x + n.0 * (r + 8.5), y + n.1 * (r + 8.5));
                    self.v = (n.0 * 480.0, n.1 * 480.0);
                    self.score += 100;
                    if let Some(c) = self.eclair.get_mut(k) {
                        *c = 0.2;
                    }
                }
            }
        }
        let n = (self.v.0 * self.v.0 + self.v.1 * self.v.1).sqrt();
        if n > 1100.0 {
            self.v.0 *= 1100.0 / n;
            self.v.1 *= 1100.0 / n;
        }
        for c in &mut self.eclair {
            *c -= dt;
        }
        if self.b.1 > H + 15.0 || self.b.0 < 150.0 || self.b.0 > 490.0 {
            self.balles = self.balles.saturating_sub(1);
            self.en_jeu = false;
        }
    }
    fn dessiner(&self, t: &Toile) {
        let fonds = [rgb(30, 10, 50), rgb(8, 30, 40), rgb(40, 20, 10)];
        let accents = [rgb(255, 80, 200), rgb(60, 230, 200), rgb(255, 170, 40)];
        t.fond(rgb(10, 10, 14));
        t.rect(170.0, 0.0, 300.0, H, fonds[self.table]);
        for (a, b) in murs(self.table) {
            t.trait_(a.0, a.1, b.0, b.1, 4.0, accents[self.table]);
        }
        for (k, (x, y, r)) in bumpers(self.table).iter().enumerate() {
            let c = if self.eclair.get(k).is_some_and(|c| *c > 0.0) { Color32::WHITE } else { accents[self.table] };
            t.rond(*x, *y, *r, c);
            t.rond(*x, *y, r * 0.5, fonds[self.table]);
        }
        let bg = Self::bout(PIV_G, self.ag, true);
        let bd = Self::bout(PIV_D, self.ad, false);
        t.trait_(PIV_G.0, PIV_G.1, bg.0, bg.1, 9.0, rgb(240, 240, 240));
        t.trait_(PIV_D.0, PIV_D.1, bd.0, bd.1, 9.0, rgb(240, 240, 240));
        t.rond(self.b.0, self.b.1, 8.0, gris(220));
        t.texte(85.0, 60.0, &format!("Table {}", self.table + 1), 20.0, accents[self.table]);
        t.texte(85.0, 100.0, &format!("Balles {}", self.balles), 16.0, Color32::WHITE);
        if !self.en_jeu && self.balles > 0 {
            t.texte(555.0, 200.0, "Espace : lancer", 15.0, Color32::WHITE);
            t.texte(555.0, 225.0, "T : autre table", 15.0, gris(180));
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.balles == 0
    }
}

// ---------------- Bulles ----------------

const BR: f32 = 14.0;
const BX: f32 = 96.0;
const LIGNES: usize = 13;
const COLS: usize = 16;

pub struct Bulles {
    grille: Vec<Vec<Option<u8>>>,
    decal: usize,
    tir: Option<((f32, f32), (f32, f32), u8)>,
    suivante: u8,
    actuelle: u8,
    coups: u32,
    score: i64,
    perdu: bool,
    angle: f32,
}

fn couleur_bulle(c: u8) -> Color32 {
    [rgb(255, 80, 90), rgb(255, 200, 50), rgb(80, 200, 110), rgb(70, 150, 255), rgb(200, 100, 255)][c as usize % 5]
}

impl Bulles {
    pub fn new() -> Self {
        let mut grille = vec![vec![None; COLS]; LIGNES];
        for ligne in grille.iter_mut().take(5) {
            for c in ligne.iter_mut() {
                *c = Some(de(5) as u8);
            }
        }
        let mut b = Bulles { grille, decal: 0, tir: None, suivante: de(5) as u8, actuelle: de(5) as u8, coups: 0, score: 0, perdu: false, angle: -PI / 2.0 };
        b.nettoyer_bord();
        b
    }
    fn pos(&self, r: usize, c: usize) -> (f32, f32) {
        let dec = if (r + self.decal) % 2 == 1 { BR } else { 0.0 };
        (BX + BR + c as f32 * 2.0 * BR + dec, BR + r as f32 * 24.0)
    }
    fn valide(&self, r: usize, c: usize) -> bool {
        self.pos(r, c).0 <= BX + COLS as f32 * 2.0 * BR - BR + 0.1
    }
    fn nettoyer_bord(&mut self) {
        for r in 0..LIGNES {
            for c in 0..COLS {
                if !self.valide(r, c) {
                    self.grille[r][c] = None;
                }
            }
        }
    }
    fn voisins(&self, r: usize, c: usize) -> Vec<(usize, usize)> {
        let p = self.pos(r, c);
        let mut v = vec![];
        for rr in r.saturating_sub(1)..(r + 2).min(LIGNES) {
            for cc in c.saturating_sub(1)..(c + 2).min(COLS) {
                if (rr, cc) != (r, c) && self.valide(rr, cc) && dist(p, self.pos(rr, cc)) < 2.0 * BR + 4.0 {
                    v.push((rr, cc));
                }
            }
        }
        v
    }
    fn poser(&mut self, x: f32, y: f32, coul: u8) {
        let mut mieux = (f32::MAX, 0, 0);
        for r in 0..LIGNES {
            for c in 0..COLS {
                if self.grille[r][c].is_none() && self.valide(r, c) {
                    let d = dist((x, y), self.pos(r, c));
                    if d < mieux.0 {
                        mieux = (d, r, c);
                    }
                }
            }
        }
        let (_, r, c) = mieux;
        self.grille[r][c] = Some(coul);
        // même couleur
        let mut groupe = vec![(r, c)];
        let mut i = 0;
        while i < groupe.len() {
            let (gr, gc) = groupe[i];
            for (vr, vc) in self.voisins(gr, gc) {
                if self.grille[vr][vc] == Some(coul) && !groupe.contains(&(vr, vc)) {
                    groupe.push((vr, vc));
                }
            }
            i += 1;
        }
        if groupe.len() >= 3 {
            for (gr, gc) in &groupe {
                self.grille[*gr][*gc] = None;
            }
            self.score += groupe.len() as i64 * 10;
            // bulles qui ne tiennent plus
            let mut tient = vec![];
            for c in 0..COLS {
                if self.grille[0][c].is_some() {
                    tient.push((0, c));
                }
            }
            let mut i = 0;
            while i < tient.len() {
                let (gr, gc) = tient[i];
                for v in self.voisins(gr, gc) {
                    if self.grille[v.0][v.1].is_some() && !tient.contains(&v) {
                        tient.push(v);
                    }
                }
                i += 1;
            }
            for r in 0..LIGNES {
                for c in 0..COLS {
                    if self.grille[r][c].is_some() && !tient.contains(&(r, c)) {
                        self.grille[r][c] = None;
                        self.score += 20;
                    }
                }
            }
        }
        self.coups += 1;
        if self.coups % 7 == 0 {
            self.grille.pop();
            let neuve: Vec<Option<u8>> = (0..COLS).map(|_| Some(de(5) as u8)).collect();
            self.grille.insert(0, neuve);
            self.decal = (self.decal + 1) % 2;
            self.nettoyer_bord();
        }
        if self.grille[LIGNES - 1].iter().any(|c| c.is_some()) {
            self.perdu = true;
        }
    }
}

impl Jeu for Bulles {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let canon = (320.0, 380.0);
        if let Some(s) = e.souris {
            self.angle = (s.y - canon.1).atan2(s.x - canon.0).clamp(-PI + 0.15, -0.15);
        }
        self.angle = (self.angle + e.solo.ax() * 1.8 * dt).clamp(-PI + 0.15, -0.15);
        if self.tir.is_none() && (e.clic || e.solo.action()) {
            self.tir = Some((canon, (self.angle.cos() * 720.0, self.angle.sin() * 720.0), self.actuelle));
            self.actuelle = self.suivante;
            self.suivante = de(5) as u8;
        }
        if let Some((mut p, mut v, coul)) = self.tir {
            let mut pose = false;
            for _ in 0..4 {
                p.0 += v.0 * dt / 4.0;
                p.1 += v.1 * dt / 4.0;
                if p.0 < BX + BR || p.0 > BX + COLS as f32 * 2.0 * BR - BR {
                    v.0 = -v.0;
                    p.0 = p.0.clamp(BX + BR, BX + COLS as f32 * 2.0 * BR - BR);
                }
                if p.1 < BR {
                    pose = true;
                }
                for r in 0..LIGNES {
                    for c in 0..COLS {
                        if self.grille[r][c].is_some() && dist(p, self.pos(r, c)) < 2.0 * BR - 3.0 {
                            pose = true;
                        }
                    }
                }
                if pose {
                    break;
                }
            }
            if pose {
                self.tir = None;
                self.poser(p.0, p.1, coul);
            } else {
                self.tir = Some((p, v, coul));
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(14, 18, 34));
        t.rect(BX, 0.0, COLS as f32 * 2.0 * BR, H, rgb(24, 30, 54));
        t.trait_(BX, LIGNES as f32 * 24.0 - 10.0, BX + COLS as f32 * 2.0 * BR, LIGNES as f32 * 24.0 - 10.0, 1.0, rgb(255, 80, 80));
        for r in 0..LIGNES {
            for c in 0..COLS {
                if let Some(k) = self.grille[r][c] {
                    let (x, y) = self.pos(r, c);
                    t.rond(x, y, BR - 1.0, couleur_bulle(k));
                    t.rond(x - 4.0, y - 4.0, 3.0, Color32::from_white_alpha(120));
                }
            }
        }
        let canon = (320.0, 380.0);
        for k in 1..8 {
            let d = k as f32 * 22.0;
            t.rond(canon.0 + self.angle.cos() * d, canon.1 + self.angle.sin() * d, 2.0, gris(150));
        }
        if let Some((p, _, c)) = self.tir {
            t.rond(p.0, p.1, BR - 1.0, couleur_bulle(c));
        } else {
            t.rond(canon.0, canon.1, BR - 1.0, couleur_bulle(self.actuelle));
        }
        t.texte(560.0, 370.0, "suivante", 12.0, gris(180));
        t.rond(560.0, 345.0, BR - 1.0, couleur_bulle(self.suivante));
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.perdu || self.grille.iter().all(|l| l.iter().all(|c| c.is_none()))
    }
}

// ---------------- Tir à l'arc ----------------

pub struct Arc {
    vent: f32,
    cible: (f32, f32),
    fleche: Option<((f32, f32), (f32, f32))>,
    plantees: Vec<(f32, f32)>,
    tension: f32,
    tire: bool,
    reste: u32,
    score: i64,
    dernier: Option<i64>,
    vise: (f32, f32),
}

impl Arc {
    pub fn new() -> Self {
        Arc { vent: entre(-80.0, 80.0), cible: (entre(420.0, 590.0), entre(200.0, 330.0)), fleche: None, plantees: vec![], tension: 0.0, tire: false, reste: 10, score: 0, dernier: None, vise: (400.0, 200.0) }
    }
}

impl Jeu for Arc {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let archer = (60.0, 320.0);
        if let Some(s) = e.souris {
            self.vise = (s.x, s.y);
        }
        if self.fleche.is_none() && self.reste > 0 {
            if e.tenu || e.solo.a {
                self.tire = true;
                self.tension = (self.tension + dt / 1.1).min(1.0);
            } else if self.tire {
                self.tire = false;
                let a = (self.vise.1 - archer.1).atan2(self.vise.0 - archer.0);
                let v = 300.0 + 520.0 * self.tension;
                self.fleche = Some((archer, (a.cos() * v, a.sin() * v)));
                self.tension = 0.0;
                self.reste -= 1;
            }
        }
        if let Some((mut p, mut v)) = self.fleche {
            v.0 += self.vent * dt;
            v.1 += 320.0 * dt;
            let avant = p;
            p.0 += v.0 * dt;
            p.1 += v.1 * dt;
            // la cible est un disque vertical vu de côté : ligne en x = cible.0
            if avant.0 < self.cible.0 && p.0 >= self.cible.0 {
                let y = avant.1 + (p.1 - avant.1) * (self.cible.0 - avant.0) / (p.0 - avant.0);
                let ecart = (y - self.cible.1).abs();
                if ecart < 40.0 {
                    let pts = (10 - (ecart / 4.0) as i64).max(1);
                    self.score += pts;
                    self.dernier = Some(pts);
                    self.plantees.push((self.cible.0, y));
                    self.fleche = None;
                    self.nouvelle();
                    return;
                }
            }
            if p.1 > 350.0 || p.0 > L + 20.0 || p.0 < -20.0 {
                self.dernier = Some(0);
                self.fleche = None;
                self.nouvelle();
                return;
            }
            self.fleche = Some((p, v));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 210, 250));
        t.rect(0.0, 350.0, L, 50.0, rgb(90, 170, 80));
        let (cx, cy) = self.cible;
        t.rect(cx - 3.0, cy, 6.0, 350.0 - cy, rgb(120, 80, 40));
        for (k, c) in [rgb(255, 255, 255), rgb(30, 30, 30), rgb(60, 120, 255), rgb(240, 60, 60), rgb(255, 220, 0)].iter().enumerate() {
            let h = 40.0 - k as f32 * 8.0;
            t.rect_rond(cx - 5.0, cy - h, 10.0, h * 2.0, 4.0, *c);
        }
        for (x, y) in &self.plantees {
            t.trait_(*x - 25.0, *y, *x, *y, 2.0, rgb(80, 50, 20));
        }
        // archer
        t.rond(60.0, 300.0, 9.0, rgb(240, 200, 160));
        t.trait_(60.0, 310.0, 60.0, 340.0, 4.0, rgb(40, 90, 50));
        let a = (self.vise.1 - 320.0).atan2(self.vise.0 - 60.0);
        t.trait_(60.0, 320.0, 60.0 + a.cos() * 30.0, 320.0 + a.sin() * 30.0, 3.0, rgb(100, 60, 20));
        if self.tire {
            t.jauge(30.0, 360.0, 80.0, 8.0, self.tension, rgb(255, 120, 0));
        }
        if let Some((p, v)) = self.fleche {
            let n = (v.0 * v.0 + v.1 * v.1).sqrt().max(1.0);
            t.trait_(p.0 - v.0 / n * 25.0, p.1 - v.1 / n * 25.0, p.0, p.1, 2.0, rgb(60, 40, 20));
        }
        // vent
        t.texte(320.0, 20.0, &format!("Vent {:+.0}", self.vent / 8.0), 16.0, rgb(20, 40, 80));
        t.trait_(320.0, 38.0, 320.0 + self.vent, 38.0, 4.0, rgb(20, 40, 80));
        if let Some(d) = self.dernier {
            t.texte(320.0, 70.0, &if d == 0 { "Raté !".to_string() } else { format!("+{d}") }, 22.0, rgb(200, 30, 30));
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.reste == 0 && self.fleche.is_none()
    }
    fn etat(&self) -> String {
        format!("🏹 {} flèches", self.reste)
    }
}

impl Arc {
    fn nouvelle(&mut self) {
        self.vent = entre(-100.0, 100.0);
        if rnd() < 0.5 {
            self.cible = (entre(380.0, 600.0), entre(180.0, 330.0));
            self.plantees.clear();
        }
    }
}

// ---------------- Couteaux ----------------

pub struct Couteaux {
    rot: f32,
    vrot: f32,
    temps: f32,
    plantes: Vec<f32>,
    pommes: Vec<f32>,
    vol: Option<f32>,
    reste: u32,
    niveau: u32,
    score: i64,
    perdu: bool,
}

const BUCHE: (f32, f32) = (320.0, 150.0);
const RAYON_B: f32 = 62.0;

impl Couteaux {
    pub fn new() -> Self {
        let mut c = Couteaux { rot: 0.0, vrot: 2.0, temps: 0.0, plantes: vec![], pommes: vec![], vol: None, reste: 0, niveau: 0, score: 0, perdu: false };
        c.niveau_suivant();
        c
    }
    fn niveau_suivant(&mut self) {
        self.niveau += 1;
        self.reste = 5 + self.niveau.min(6);
        self.plantes = (0..(self.niveau / 2).min(4)).map(|_| entre(0.0, TAU)).collect();
        self.pommes = (0..1 + de(2)).map(|_| entre(0.0, TAU)).collect();
    }
}

fn ecart_angle(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

impl Jeu for Couteaux {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        let n = self.niveau as f32;
        self.vrot = 2.0 + n * 0.25 + if self.niveau >= 3 { (self.temps * 0.9).sin() * (1.5 + n * 0.3) } else { 0.0 };
        self.rot = (self.rot + self.vrot * dt).rem_euclid(TAU);
        if self.vol.is_none() && self.reste > 0 && (e.clic || e.solo.action()) {
            self.vol = Some(360.0);
        }
        if let Some(y) = self.vol {
            let y = y - 1400.0 * dt;
            if y <= BUCHE.1 + RAYON_B {
                // angle local où le couteau se plante (en bas de la bûche)
                let local = (PI / 2.0 - self.rot).rem_euclid(TAU);
                if self.plantes.iter().any(|a| ecart_angle(*a, local) < 0.2) {
                    self.perdu = true;
                }
                if let Some(k) = self.pommes.iter().position(|a| ecart_angle(*a, local) < 0.25) {
                    self.pommes.remove(k);
                    self.score += 5;
                }
                self.plantes.push(local);
                self.score += 1;
                self.reste -= 1;
                self.vol = None;
                if self.reste == 0 && !self.perdu {
                    self.score += 10;
                    self.niveau_suivant();
                }
            } else {
                self.vol = Some(y);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 26, 40));
        for a in &self.plantes {
            let w = a + self.rot;
            let (c, s) = (w.cos(), w.sin());
            t.trait_(BUCHE.0 + c * (RAYON_B - 5.0), BUCHE.1 + s * (RAYON_B - 5.0), BUCHE.0 + c * (RAYON_B + 45.0), BUCHE.1 + s * (RAYON_B + 45.0), 5.0, gris(210));
        }
        t.rond(BUCHE.0, BUCHE.1, RAYON_B, rgb(150, 100, 60));
        t.cercle(BUCHE.0, BUCHE.1, RAYON_B * 0.6, 2.0, rgb(120, 75, 40));
        t.cercle(BUCHE.0, BUCHE.1, RAYON_B * 0.3, 2.0, rgb(120, 75, 40));
        for a in &self.pommes {
            let w = a + self.rot;
            t.rond(BUCHE.0 + w.cos() * (RAYON_B + 10.0), BUCHE.1 + w.sin() * (RAYON_B + 10.0), 9.0, rgb(230, 40, 40));
        }
        if let Some(y) = self.vol {
            t.trait_(320.0, y, 320.0, y + 50.0, 5.0, gris(210));
        } else if self.reste > 0 {
            t.trait_(320.0, 340.0, 320.0, 390.0, 5.0, gris(210));
        }
        for k in 0..self.reste {
            t.trait_(20.0, 380.0 - k as f32 * 16.0, 40.0, 380.0 - k as f32 * 16.0, 3.0, gris(170));
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.perdu
    }
    fn etat(&self) -> String {
        format!("Niveau {}", self.niveau)
    }
}

// ---------------- Ninja des fruits ----------------

struct Fruit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    sorte: usize,
    bombe: bool,
    coupe: bool,
}

pub struct NinjaFruits {
    fruits: Vec<Fruit>,
    trace: Vec<(f32, f32, f32)>,
    temps: f32,
    lancer: f32,
    vies: u32,
    score: i64,
    boum: bool,
}

impl NinjaFruits {
    pub fn new() -> Self {
        NinjaFruits { fruits: vec![], trace: vec![], temps: 0.0, lancer: 1.0, vies: 3, score: 0, boum: false }
    }
}

impl Jeu for NinjaFruits {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.lancer -= dt;
        if self.lancer <= 0.0 {
            self.lancer = entre(0.6, 1.4) / (1.0 + self.temps / 60.0);
            for _ in 0..1 + de(3) {
                let x = entre(100.0, 540.0);
                self.fruits.push(Fruit { x, y: H + 20.0, vx: (320.0 - x) * entre(0.2, 0.6), vy: entre(-620.0, -520.0), r: entre(16.0, 24.0), sorte: de(5), bombe: rnd() < 0.12, coupe: false });
            }
        }
        if let (Some(s), true) = (e.souris, e.tenu) {
            self.trace.push((s.x, s.y, self.temps));
        }
        self.trace.retain(|p| self.temps - p.2 < 0.15);
        let segments: Vec<((f32, f32), (f32, f32))> = self.trace.windows(2).map(|w| ((w[0].0, w[0].1), (w[1].0, w[1].1))).collect();
        for f in &mut self.fruits {
            f.vy += 600.0 * dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            if !f.coupe && segments.iter().any(|(a, b)| dist(*a, *b) > 4.0 && dist_seg((f.x, f.y), *a, *b) < f.r) {
                f.coupe = true;
                if f.bombe {
                    self.boum = true;
                } else {
                    self.score += 1;
                }
            }
        }
        let mut rates = 0;
        self.fruits.retain(|f| {
            if f.y > H + 40.0 && f.vy > 0.0 {
                if !f.coupe && !f.bombe {
                    rates += 1;
                }
                return false;
            }
            true
        });
        self.vies = self.vies.saturating_sub(rates);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 36, 20));
        for k in 0..8 {
            t.rect(0.0, k as f32 * 50.0 + 48.0, L, 3.0, rgb(50, 28, 14));
        }
        let couleurs = [rgb(60, 190, 70), rgb(255, 150, 30), rgb(230, 40, 60), rgb(250, 220, 60), rgb(150, 60, 200)];
        for f in &self.fruits {
            if f.bombe {
                t.rond(f.x, f.y, f.r, rgb(20, 20, 20));
                t.trait_(f.x, f.y - f.r, f.x + 6.0, f.y - f.r - 10.0, 2.0, rgb(255, 160, 0));
                if f.coupe {
                    t.rond(f.x, f.y, f.r * 3.0, Color32::from_rgba_unmultiplied(255, 200, 0, 150));
                }
            } else if f.coupe {
                t.rond(f.x - f.r * 0.7, f.y, f.r * 0.7, couleurs[f.sorte]);
                t.rond(f.x + f.r * 0.7, f.y + 6.0, f.r * 0.7, couleurs[f.sorte]);
            } else {
                t.rond(f.x, f.y, f.r, couleurs[f.sorte]);
                t.rond(f.x - f.r * 0.3, f.y - f.r * 0.3, f.r * 0.25, Color32::from_white_alpha(90));
            }
        }
        let pts: Vec<(f32, f32)> = self.trace.iter().map(|p| (p.0, p.1)).collect();
        if pts.len() > 1 {
            t.ligne(&pts, 4.0, Color32::WHITE);
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0 || self.boum
    }
    fn etat(&self) -> String {
        format!("❤ {}", self.vies)
    }
}

// ---------------- Stock-car ----------------

struct Auto {
    x: f32,
    y: f32,
    a: f32,
    v: f32,
    pv: f32,
    couleur: Color32,
}

pub struct StockCar {
    autos: Vec<Auto>,
    manche: u32,
    score: i64,
    flash: f32,
}

impl StockCar {
    pub fn new() -> Self {
        let mut s = StockCar { autos: vec![], manche: 0, score: 0, flash: 0.0 };
        s.manche_suivante();
        s
    }
    fn manche_suivante(&mut self) {
        self.manche += 1;
        let pv = self.autos.first().map(|a| (a.pv + 30.0).min(100.0)).unwrap_or(100.0);
        self.autos = vec![Auto { x: 320.0, y: 200.0, a: 0.0, v: 0.0, pv, couleur: rgb(255, 90, 140) }];
        for k in 0..(2 + self.manche).min(7) {
            let a = k as f32 / (2 + self.manche).min(7) as f32 * TAU;
            self.autos.push(Auto { x: 320.0 + a.cos() * 250.0, y: 200.0 + a.sin() * 150.0, a: a + PI, v: 0.0, pv: 60.0, couleur: [rgb(80, 160, 255), rgb(255, 200, 60), rgb(120, 220, 120), rgb(200, 120, 255), rgb(255, 140, 60)][k as usize % 5] });
        }
    }
}

impl Jeu for StockCar {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.flash -= dt;
        let n = self.autos.len();
        let cibles: Vec<(f32, f32)> = self.autos.iter().map(|a| (a.x, a.y)).collect();
        for (i, a) in self.autos.iter_mut().enumerate() {
            if a.pv <= 0.0 {
                a.v *= 0.9;
                continue;
            }
            let (gaz, volant) = if i == 0 {
                (-e.solo.ay(), e.solo.ax())
            } else {
                // vise la voiture vivante la plus proche
                let mut mieux = (f32::MAX, (320.0, 200.0));
                for (j, c) in cibles.iter().enumerate() {
                    if j != i {
                        let d = dist((a.x, a.y), *c);
                        if d < mieux.0 {
                            mieux = (d, *c);
                        }
                    }
                }
                let voulu = (mieux.1 .1 - a.y).atan2(mieux.1 .0 - a.x);
                let diff = (voulu - a.a + PI).rem_euclid(TAU) - PI;
                (0.8, diff.signum() * diff.abs().min(1.0))
            };
            a.v = (a.v + gaz * 300.0 * dt).clamp(-120.0, 260.0);
            a.v *= 0.99;
            a.a += volant * 2.8 * dt * (a.v / 200.0).clamp(-1.0, 1.0);
            a.x += a.a.cos() * a.v * dt;
            a.y += a.a.sin() * a.v * dt;
            if a.x < 15.0 || a.x > L - 15.0 || a.y < 15.0 || a.y > H - 15.0 {
                a.x = a.x.clamp(15.0, L - 15.0);
                a.y = a.y.clamp(15.0, H - 15.0);
                a.v = -a.v * 0.4;
            }
        }
        for i in 0..n {
            for j in i + 1..n {
                let d = dist((self.autos[i].x, self.autos[i].y), (self.autos[j].x, self.autos[j].y));
                if d < 26.0 && d > 0.01 {
                    let nx = (self.autos[j].x - self.autos[i].x) / d;
                    let ny = (self.autos[j].y - self.autos[i].y) / d;
                    // qui fonce sur qui ?
                    let vi = self.autos[i].a.cos() * self.autos[i].v * nx + self.autos[i].a.sin() * self.autos[i].v * ny;
                    let vj = -(self.autos[j].a.cos() * self.autos[j].v * nx + self.autos[j].a.sin() * self.autos[j].v * ny);
                    let force = (vi.max(0.0) + vj.max(0.0)) / 35.0;
                    let (di, dj) = if vi > vj { (force * 0.3, force) } else { (force, force * 0.3) };
                    let (avant_i, avant_j) = (self.autos[i].pv, self.autos[j].pv);
                    self.autos[i].pv -= di;
                    self.autos[j].pv -= dj;
                    if i == 0 && avant_j > 0.0 {
                        self.score += dj as i64;
                        if self.autos[j].pv <= 0.0 {
                            self.score += 50;
                        }
                    }
                    if i == 0 && di > 2.0 && avant_i > 0.0 {
                        self.flash = 0.2;
                    }
                    let pousse = (26.0 - d) / 2.0;
                    self.autos[i].x -= nx * pousse;
                    self.autos[i].y -= ny * pousse;
                    self.autos[j].x += nx * pousse;
                    self.autos[j].y += ny * pousse;
                    self.autos[i].v *= 0.5;
                    self.autos[j].v *= 0.5;
                }
            }
        }
        if self.autos[0].pv > 0.0 && self.autos[1..].iter().all(|a| a.pv <= 0.0) {
            self.score += 100;
            self.manche_suivante();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 100, 80));
        t.cadre(4.0, 4.0, L - 8.0, H - 8.0, 6.0, rgb(230, 230, 230));
        for a in &self.autos {
            let c = if a.pv <= 0.0 { gris(60) } else { a.couleur };
            let (ca, sa) = (a.a.cos(), a.a.sin());
            let coin = |l: f32, w: f32| (a.x + ca * l - sa * w, a.y + sa * l + ca * w);
            t.poly(&[coin(16.0, 9.0), coin(16.0, -9.0), coin(-16.0, -9.0), coin(-16.0, 9.0)], c);
            let p = coin(6.0, 0.0);
            t.rond(p.0, p.1, 4.0, Color32::from_black_alpha(120));
            if a.pv > 0.0 {
                t.jauge(a.x - 15.0, a.y - 22.0, 30.0, 3.0, a.pv / 100.0, rgb(80, 230, 80));
            }
        }
        if self.flash > 0.0 {
            t.cadre(0.0, 0.0, L, H, 10.0, rgb(255, 60, 60));
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.autos[0].pv <= 0.0
    }
    fn etat(&self) -> String {
        format!("Manche {} · ❤ {:.0}", self.manche, self.autos[0].pv.max(0.0))
    }
}
