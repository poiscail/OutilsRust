//! Salle d'arcade, jeux 2 : karting, motocross, skate, surf, ski, luge, catapulte, bombes à plusieurs,
//! robots sumo, ballon prisonnier, astéroïdes, sous-marin, dragon.
use crate::arcade::*;
use eframe::egui::Color32;
use std::f32::consts::{PI, TAU};

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🏎 Karting 3D", aide: "↑ accélère, ← → tourne. 3 tours de circuit contre 5 karts. Hors piste, ça freine.", creer: || Box::new(Karting::new()) },
        Def { nom: "🏍 Motocross", aide: "→ accélère, ← freine. En l'air, ← → fait tourner la moto : fais des saltos et retombe sur les roues.", creer: || Box::new(Motocross::new()) },
        Def { nom: "🛹 Skate", aide: "Espace pour sauter, en l'air ← → ↑ ↓ pour des figures. Retombe avant de toucher le sol en pleine figure !", creer: || Box::new(Skate::new()) },
        Def { nom: "🏄 Surf", aide: "↑ ↓ pour monter et descendre sur la vague, Espace en haut de la vague pour sauter. Évite les rochers.", creer: || Box::new(Surf::new()) },
        Def { nom: "⛷ Ski entre les portes", aide: "← → pour tourner. Passe entre chaque paire de drapeaux. Une porte ratée = 5 secondes de pénalité.", creer: || Box::new(Ski::new()) },
        Def { nom: "🛷 Luge", aide: "← → pour rester dans la piste qui descend à l'infini. Les bords te ralentissent, les étoiles donnent des points.", creer: || Box::new(Luge::new()) },
        Def { nom: "🏰 Catapulte", aide: "Clique et garde appuyé pour viser, relâche pour lancer. Fais tomber les rois des tours. 3 boulets par niveau.", creer: || Box::new(Catapulte::new()) },
        Def { nom: "💣 Bombes dans le labyrinthe", aide: "J1 ZQSD + Espace, J2 flèches + Entrée, plus deux robots. Pose des bombes, casse les murs, reste le dernier.", creer: || Box::new(Bombes::new()) },
        Def { nom: "🤖 Robots sumo", aide: "J1 ZQSD + Espace (élan), J2 flèches + Entrée (ou l'ordi). Pousse l'autre robot hors de l'arène. 5 manches.", creer: || Box::new(Sumo::new()) },
        Def { nom: "🏐 Ballon prisonnier", aide: "J1 ZQSD + Espace, J2 flèches + Entrée (ou l'ordi). Ramasse le ballon et touche l'autre. Premier à 5.", creer: || Box::new(Prisonnier::new()) },
        Def { nom: "☄ Astéroïdes", aide: "← → tourne, ↑ avance, Espace tire. Les gros rochers se cassent en petits.", creer: || Box::new(Asteroides::new()) },
        Def { nom: "🌊 Sous-marin", aide: "↑ ↓ (ou souris) pour monter et descendre, Espace pour une torpille. Évite les mines, attrape les bulles d'air.", creer: || Box::new(SousMarin::new()) },
        Def { nom: "🐉 Dragon", aide: "Flèches pour voler, Espace tenu pour cracher du feu sur les châteaux. Attention aux flèches des archers.", creer: || Box::new(Dragon::new()) },
    ]
}

// ---------------- Karting (pseudo 3D) ----------------

pub struct Karting {
    /// Courbure de chaque segment de piste.
    piste: Vec<f32>,
    pos: f32,
    x: f32,
    v: f32,
    tours: u32,
    temps: f32,
    rivaux: Vec<(f32, f32, f32)>,
    fini: bool,
}

const SEG: f32 = 20.0;

impl Karting {
    pub fn new() -> Self {
        let mut piste = vec![];
        for k in 0..12 {
            let c = [0.0, 1.5, 0.0, -2.0, -1.0, 0.0, 2.5, 0.0, -1.5, 1.0, 0.0, -2.5][k];
            for i in 0..40 {
                let f = (i as f32 / 40.0 * PI).sin();
                piste.push(c * f);
            }
        }
        let rivaux = (0..5).map(|k| (k as f32 * 60.0 + 60.0, entre(-0.6, 0.6), entre(150.0, 205.0))).collect();
        Karting { piste, pos: 0.0, x: 0.0, v: 0.0, tours: 0, temps: 0.0, rivaux, fini: false }
    }
    fn longueur(&self) -> f32 {
        self.piste.len() as f32 * SEG
    }
    fn place(&self) -> usize {
        let moi = self.tours as f32 * self.longueur() + self.pos;
        1 + self.rivaux.iter().filter(|r| r.0 > moi).count()
    }
}

impl Jeu for Karting {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        let gaz = e.solo.h || e.solo.a;
        self.v += if gaz { 140.0 } else { -60.0 } * dt;
        if e.solo.b {
            self.v -= 200.0 * dt;
        }
        if self.x.abs() > 1.0 {
            self.v -= 180.0 * dt;
        }
        self.v = self.v.clamp(0.0, 230.0);
        let k = ((self.pos / SEG) as usize) % self.piste.len();
        let courbe = self.piste[k];
        self.x += e.solo.ax() * 1.8 * dt * (self.v / 230.0 + 0.2);
        self.x -= courbe * 0.5 * dt * (self.v / 230.0).powi(2);
        self.x = self.x.clamp(-1.8, 1.8);
        self.pos += self.v * dt;
        let l = self.longueur();
        if self.pos >= l {
            self.pos -= l;
            self.tours += 1;
            if self.tours >= 3 {
                self.fini = true;
            }
        }
        for r in &mut self.rivaux {
            r.0 += r.2 * dt;
            // contact
            let moi = self.tours as f32 * l + self.pos;
            if (r.0 - moi).abs() < 8.0 && (r.1 - self.x).abs() < 0.3 {
                self.v *= 0.6;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        let horizon = 170.0;
        t.fond(rgb(120, 190, 255));
        let k0 = ((self.pos / SEG) as usize) % self.piste.len();
        let decor = self.piste[k0] * -30.0;
        for i in 0..6 {
            let x = (i as f32 * 140.0 + decor * 3.0).rem_euclid(L + 100.0) - 50.0;
            t.poly(&[(x - 70.0, horizon), (x, horizon - 50.0 - (i % 3) as f32 * 15.0), (x + 70.0, horizon)], rgb(90, 130, 110));
        }
        t.rect(0.0, horizon, L, H - horizon, rgb(60, 150, 60));
        // de loin vers près
        let n = 80;
        let mut cx = 0.0;
        let mut dx = 0.0;
        let mut pts = vec![];
        for i in 0..n {
            let k = (k0 + i) % self.piste.len();
            dx += self.piste[k] * 0.012;
            cx += dx;
            pts.push(cx);
        }
        let base = |i: usize| {
            let z = 1.0 + i as f32 * 0.25;
            let y = horizon + (H - horizon) / z;
            let w = 300.0 / z;
            let x = 320.0 + (pts[i] - self.x * 0.0) * 260.0 / z * 0.0 + (pts[i] * 40.0 - self.x * 300.0) / z;
            (x, y, w)
        };
        for i in (1..n).rev() {
            let (x1, y1, w1) = base(i);
            let (x0, y0, w0) = base(i - 1);
            let k = (k0 + i) as usize;
            let bande = (k / 3) % 2 == 0;
            t.poly(&[(x1 - w1 * 1.2, y1), (x1 + w1 * 1.2, y1), (x0 + w0 * 1.2, y0), (x0 - w0 * 1.2, y0)], if bande { rgb(220, 40, 40) } else { Color32::WHITE });
            t.poly(&[(x1 - w1, y1), (x1 + w1, y1), (x0 + w0, y0), (x0 - w0, y0)], if bande { gris(100) } else { gris(110) });
            if k % (self.piste.len()) == 0 {
                t.poly(&[(x1 - w1, y1), (x1 + w1, y1), (x0 + w0, y0), (x0 - w0, y0)], Color32::WHITE);
            }
        }
        // rivaux devant
        let l = self.longueur();
        let moi = self.tours as f32 * l + self.pos;
        let mut tri: Vec<&(f32, f32, f32)> = self.rivaux.iter().filter(|r| r.0 > moi && r.0 - moi < n as f32 * SEG).collect();
        tri.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        for r in tri {
            let i = (((r.0 - moi) / SEG) as usize).min(n - 1);
            let (x, y, w) = base(i);
            let rx = x + r.1 * w;
            let s = w / 300.0 * 60.0;
            t.rect_rond(rx - s, y - s * 0.8, s * 2.0, s * 0.8, s * 0.2, rgb(60, 120, 255));
            t.rond(rx, y - s * 0.9, s * 0.35, rgb(255, 220, 0));
        }
        // mon kart
        let kx = 320.0;
        t.rect_rond(kx - 40.0, 330.0, 80.0, 34.0, 8.0, rgb(230, 50, 90));
        t.rect(kx - 48.0, 352.0, 16.0, 20.0, gris(20));
        t.rect(kx + 32.0, 352.0, 16.0, 20.0, gris(20));
        t.rond(kx, 325.0, 12.0, rgb(255, 230, 200));
        t.texte_g(10.0, 20.0, &format!("Tour {}/3 · {:.1} s · place {}/6 · {:.0} km/h", (self.tours + 1).min(3), self.temps, self.place(), self.v * 0.6), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        if self.fini { ((7 - self.place()) as i64) * 1000 + (300.0 - self.temps).max(0.0) as i64 } else { 0 }
    }
    fn fini(&self) -> bool {
        self.fini
    }
    fn etat(&self) -> String {
        if self.fini { format!("Arrivée en place {} en {:.1} s", self.place(), self.temps) } else { String::new() }
    }
}

// ---------------- Motocross ----------------

fn sol_moto(x: f32) -> f32 {
    300.0 - (x * 0.006).sin() * 40.0 - ((x * 0.017).sin().max(0.0)).powi(3) * 90.0 - (x * 0.0021).sin() * 30.0
}

pub struct Motocross {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    a: f32,
    va: f32,
    en_l_air: bool,
    rotation: f32,
    score: i64,
    message: (String, f32),
    tombe: bool,
}

impl Motocross {
    pub fn new() -> Self {
        Motocross { x: 0.0, y: sol_moto(0.0), vx: 0.0, vy: 0.0, a: 0.0, va: 0.0, en_l_air: false, rotation: 0.0, score: 0, message: (String::new(), 0.0), tombe: false }
    }
}

impl Jeu for Motocross {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.message.1 -= dt;
        let pente = (sol_moto(self.x + 5.0) - sol_moto(self.x - 5.0)) / 10.0;
        let angle_sol = pente.atan();
        if !self.en_l_air {
            if e.solo.d || e.solo.h || e.solo.a {
                self.vx += 260.0 * dt;
            }
            if e.solo.g {
                self.vx -= 300.0 * dt;
            }
            self.vx -= pente * 300.0 * dt;
            self.vx = self.vx.clamp(0.0, 420.0);
            self.vx *= 0.995;
            self.x += self.vx * dt;
            let ny = sol_moto(self.x);
            let nouvelle_pente = (sol_moto(self.x + 5.0) - sol_moto(self.x - 5.0)) / 10.0;
            // décolle si la pente devient plus douce brutalement (bosse)
            if nouvelle_pente - pente > 0.02 * self.vx / 100.0 && self.vx > 180.0 {
                self.en_l_air = true;
                self.vy = pente * self.vx;
                self.va = 0.0;
                self.rotation = 0.0;
            }
            self.y = ny;
            self.a = angle_sol;
        } else {
            self.va += e.solo.ax() * 9.0 * dt;
            self.va *= 0.98;
            self.a += self.va * dt;
            self.rotation += self.va * dt;
            self.vy += 600.0 * dt;
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            let s = sol_moto(self.x);
            if self.y >= s {
                self.y = s;
                self.en_l_air = false;
                let ecart = ((self.a - angle_sol + PI).rem_euclid(TAU) - PI).abs();
                if ecart > 0.7 {
                    self.tombe = true;
                    return;
                }
                let saltos = (self.rotation.abs() / TAU + 0.15) as i64;
                if saltos > 0 {
                    let pts = saltos * 200;
                    self.score += pts;
                    self.message = (format!("{} salto{} {} ! +{pts}", saltos, if saltos > 1 { "s" } else { "" }, if self.rotation < 0.0 { "arrière" } else { "avant" }), 1.5);
                } else if self.rotation.abs() < 0.2 {
                    self.score += 20;
                }
                self.a = angle_sol;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 210, 150));
        let cam = self.x - 200.0;
        let mut pts = vec![];
        for i in 0..=64 {
            let x = i as f32 * 10.0;
            pts.push((x, sol_moto(cam + x)));
        }
        for w in pts.windows(2) {
            t.poly(&[w[0], w[1], (w[1].0, H), (w[0].0, H)], rgb(140, 90, 50));
        }
        t.ligne(&pts, 3.0, rgb(90, 60, 30));
        let (bx, by) = (200.0, self.y);
        let (c, s) = (self.a.cos(), self.a.sin());
        let p = |l: f32, h: f32| (bx + c * l - s * h, by + s * l + c * h);
        let r1 = p(-18.0, -9.0);
        let r2 = p(18.0, -9.0);
        t.cercle(r1.0, r1.1, 9.0, 3.0, gris(20));
        t.cercle(r2.0, r2.1, 9.0, 3.0, gris(20));
        t.poly(&[p(-16.0, -12.0), p(16.0, -12.0), p(10.0, -22.0), p(-12.0, -20.0)], rgb(230, 60, 40));
        let tete = p(-2.0, -38.0);
        t.trait_(p(-4.0, -20.0).0, p(-4.0, -20.0).1, tete.0, tete.1, 4.0, rgb(40, 60, 160));
        t.rond(tete.0, tete.1, 6.0, rgb(255, 220, 0));
        if self.message.1 > 0.0 {
            t.texte(320.0, 60.0, &self.message.0, 22.0, rgb(160, 30, 30));
        }
        t.texte_g(10.0, 20.0, &format!("{:.0} m", self.x / 20.0), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.score + (self.x / 20.0) as i64
    }
    fn fini(&self) -> bool {
        self.tombe
    }
}

// ---------------- Skate ----------------

struct Obstacle {
    x: f32,
    sorte: u8, // 0 plot, 1 rampe, 2 rail
}

pub struct Skate {
    defile: f32,
    v: f32,
    y: f32,
    vy: f32,
    figure: Option<(&'static str, f32, i64)>,
    combo: Vec<&'static str>,
    combo_pts: i64,
    sur_rail: bool,
    obstacles: Vec<Obstacle>,
    score: i64,
    message: (String, f32),
    tombe: bool,
}

const SOL_SKATE: f32 = 320.0;

impl Skate {
    pub fn new() -> Self {
        Skate { defile: 0.0, v: 220.0, y: SOL_SKATE, vy: 0.0, figure: None, combo: vec![], combo_pts: 0, sur_rail: false, obstacles: vec![], score: 0, message: (String::new(), 0.0), tombe: false }
    }
    fn hauteur_ici(&self) -> (f32, bool) {
        let x = self.defile + 150.0;
        for o in &self.obstacles {
            match o.sorte {
                1 if x > o.x && x < o.x + 80.0 => return (SOL_SKATE - (x - o.x) * 0.5, false),
                2 if x > o.x && x < o.x + 160.0 => return (SOL_SKATE - 40.0, true),
                _ => {}
            }
        }
        (SOL_SKATE, false)
    }
}

impl Jeu for Skate {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.message.1 -= dt;
        self.v = (self.v + 3.0 * dt).min(380.0);
        self.defile += self.v * dt;
        let derniere = self.obstacles.last().map(|o| o.x).unwrap_or(400.0);
        if derniere < self.defile + L + 100.0 {
            self.obstacles.push(Obstacle { x: derniere + entre(260.0, 480.0), sorte: de(3) as u8 });
        }
        self.obstacles.retain(|o| o.x > self.defile - 300.0);
        let (sol, rail) = self.hauteur_ici();
        let en_l_air = self.y < sol - 1.0 || self.vy < 0.0;
        if !en_l_air {
            if self.figure.is_some() {
                self.tombe = true;
                return;
            }
            self.y = sol;
            self.vy = 0.0;
            if rail && !self.sur_rail {
                self.sur_rail = true;
                self.combo.push("Grind");
                self.combo_pts += 50;
            }
            if !rail {
                self.sur_rail = false;
                if !self.combo.is_empty() {
                    let mult = self.combo.len() as i64;
                    let pts = self.combo_pts * mult;
                    self.score += pts;
                    self.message = (format!("{} ×{mult} = {pts}", self.combo.join(" + ")), 1.8);
                    self.combo.clear();
                    self.combo_pts = 0;
                }
            }
            // percute un plot
            let x = self.defile + 150.0;
            if self.obstacles.iter().any(|o| o.sorte == 0 && x > o.x && x < o.x + 20.0) {
                self.tombe = true;
                return;
            }
            if e.solo.action() || e.clic {
                self.vy = -480.0;
                self.sur_rail = false;
            }
        } else {
            self.vy += 1100.0 * dt;
            self.y += self.vy * dt;
            if self.y > sol {
                self.y = sol;
            }
            if let Some((nom, reste, pts)) = &mut self.figure {
                *reste -= dt;
                if *reste <= 0.0 {
                    self.combo.push(nom);
                    self.combo_pts += *pts;
                    self.figure = None;
                }
            } else {
                let choix = [(e.solo.appui[0], "Kickflip", 100, 0.35), (e.solo.appui[1], "Heelflip", 100, 0.35), (e.solo.appui[2], "360 Flip", 200, 0.5), (e.solo.appui[3], "Shove-it", 80, 0.3)];
                for (appui, nom, pts, duree) in choix {
                    if appui {
                        self.figure = Some((nom, duree, pts));
                        break;
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(200, 220, 240));
        for k in 0..8 {
            let x = (k as f32 * 110.0 - self.defile * 0.3).rem_euclid(L + 110.0) - 60.0;
            t.rect(x, 140.0 + (k % 3) as f32 * 30.0, 70.0, SOL_SKATE - 140.0 - (k % 3) as f32 * 30.0, rgb(170, 180, 200));
        }
        t.rect(0.0, SOL_SKATE, L, H - SOL_SKATE, gris(110));
        for o in &self.obstacles {
            let x = o.x - self.defile;
            match o.sorte {
                0 => t.poly(&[(x, SOL_SKATE), (x + 10.0, SOL_SKATE - 25.0), (x + 20.0, SOL_SKATE)], rgb(255, 120, 0)),
                1 => t.poly(&[(x, SOL_SKATE), (x + 80.0, SOL_SKATE - 40.0), (x + 80.0, SOL_SKATE)], rgb(160, 110, 70)),
                _ => {
                    t.trait_(x, SOL_SKATE - 40.0, x + 160.0, SOL_SKATE - 40.0, 4.0, gris(60));
                    t.trait_(x + 10.0, SOL_SKATE - 40.0, x + 10.0, SOL_SKATE, 3.0, gris(60));
                    t.trait_(x + 150.0, SOL_SKATE - 40.0, x + 150.0, SOL_SKATE, 3.0, gris(60));
                }
            }
        }
        let x = 150.0;
        let tour = self.figure.map(|f| f.1 * 18.0).unwrap_or(0.0);
        let (c, s) = (tour.cos(), tour.sin().abs() * 0.4 + 0.1);
        t.rect_rond(x - 22.0 * c.abs().max(0.3), self.y - 6.0, 44.0 * c.abs().max(0.3), 5.0 * (1.0 + s), 2.0, rgb(200, 80, 40));
        t.rond(x - 14.0, self.y, 3.5, gris(30));
        t.rond(x + 14.0, self.y, 3.5, gris(30));
        t.trait_(x, self.y - 8.0, x, self.y - 34.0, 5.0, rgb(40, 80, 200));
        t.rond(x, self.y - 42.0, 8.0, rgb(250, 210, 170));
        if self.message.1 > 0.0 {
            t.texte(320.0, 50.0, &self.message.0, 20.0, rgb(200, 30, 90));
        }
        if !self.combo.is_empty() {
            t.texte(320.0, 80.0, &self.combo.join(" + "), 16.0, rgb(30, 30, 30));
        }
    }
    fn score(&self) -> i64 {
        self.score + (self.defile / 50.0) as i64
    }
    fn fini(&self) -> bool {
        self.tombe
    }
}

// ---------------- Surf ----------------

pub struct Surf {
    temps: f32,
    y: f32,
    saut: Option<(f32, f32)>,
    rochers: Vec<(f32, f32)>,
    score: i64,
    vies: u32,
    toucher: f32,
}

impl Surf {
    pub fn new() -> Self {
        Surf { temps: 0.0, y: 250.0, saut: None, rochers: vec![], score: 0, vies: 3, toucher: 0.0 }
    }
}

fn crete(x: f32, t: f32) -> f32 {
    150.0 + (x * 0.01 + t).sin() * 20.0
}

impl Jeu for Surf {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.toucher -= dt;
        let vitesse = 220.0 + self.temps * 3.0;
        let c = crete(160.0, self.temps);
        if let Some((h, vh)) = &mut self.saut {
            *vh += 900.0 * dt;
            *h += *vh * dt;
            if *h >= 0.0 {
                self.saut = None;
                self.score += 50;
            }
        } else {
            self.y = (self.y + e.solo.ay() * 220.0 * dt).clamp(c + 10.0, 360.0);
            if let (Some(s), true) = (e.souris, e.tenu) {
                self.y += (s.y - self.y).clamp(-220.0 * dt, 220.0 * dt);
            }
            if (e.solo.action() || e.clic) && self.y < c + 40.0 {
                self.saut = Some((0.0, -420.0));
            }
            // la vitesse dépend de la pente : plus haut = plus de points
            self.score += ((360.0 - self.y) * dt * 0.2) as i64;
        }
        for r in &mut self.rochers {
            r.0 -= vitesse * dt;
        }
        self.rochers.retain(|r| r.0 > -30.0);
        if rnd() < dt * (0.8 + self.temps / 60.0) {
            self.rochers.push((L + 20.0, entre(c + 30.0, 360.0)));
        }
        if self.saut.is_none() && self.toucher <= 0.0 && self.rochers.iter().any(|r| dist(*r, (160.0, self.y)) < 22.0) {
            self.vies = self.vies.saturating_sub(1);
            self.toucher = 1.2;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(255, 200, 150));
        let mut pts = vec![];
        for i in 0..=32 {
            let x = i as f32 * 20.0;
            pts.push((x, crete(x, self.temps)));
        }
        for w in pts.windows(2) {
            t.poly(&[w[0], w[1], (w[1].0, H), (w[0].0, H)], rgb(30, 120, 190));
        }
        for w in pts.windows(2) {
            t.poly(&[w[0], w[1], (w[1].0, w[1].1 + 30.0), (w[0].0, w[0].1 + 30.0)], rgb(60, 170, 220));
        }
        t.ligne(&pts, 4.0, Color32::WHITE);
        for r in &self.rochers {
            t.rond(r.0, r.1, 14.0, gris(80));
            t.rond(r.0 - 4.0, r.1 - 4.0, 5.0, gris(110));
        }
        let h = self.saut.map(|s| s.0).unwrap_or(0.0);
        let y = self.y + h;
        if self.toucher <= 0.0 || (self.temps * 10.0) as i32 % 2 == 0 {
            t.poly(&[(135.0, y + 6.0), (190.0, y + 2.0), (185.0, y + 8.0), (135.0, y + 10.0)], rgb(255, 230, 60));
            t.trait_(160.0, y, 160.0, y - 26.0, 5.0, rgb(200, 40, 60));
            t.rond(160.0, y - 32.0, 7.0, rgb(250, 210, 170));
        }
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

// ---------------- Ski ----------------

pub struct Ski {
    x: f32,
    a: f32,
    descente: f32,
    portes: Vec<(f32, f32)>,
    prochaine: usize,
    temps: f32,
    penalites: u32,
    arbres: Vec<(f32, f32)>,
    chute: f32,
}

const NB_PORTES: usize = 25;

impl Ski {
    pub fn new() -> Self {
        let mut portes = vec![];
        let mut x = 320.0;
        for k in 0..NB_PORTES {
            x = (x + entre(-160.0, 160.0)).clamp(100.0, 540.0);
            portes.push((x, 400.0 + k as f32 * 260.0));
        }
        let arbres = (0..120).map(|_| {
            let mut x = entre(0.0, L);
            if (x - 320.0).abs() < 260.0 {
                x = if x < 320.0 { entre(0.0, 50.0) } else { entre(590.0, L) };
            }
            (x, entre(200.0, NB_PORTES as f32 * 260.0 + 400.0))
        }).collect();
        Ski { x: 320.0, a: 0.0, descente: 0.0, portes, prochaine: 0, temps: 0.0, penalites: 0, arbres, chute: 0.0 }
    }
}

impl Jeu for Ski {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        if self.chute > 0.0 {
            self.chute -= dt;
            return;
        }
        self.a = (self.a + e.solo.ax() * 3.0 * dt).clamp(-1.2, 1.2);
        if e.solo.ax() == 0.0 {
            if let Some(s) = e.souris {
                let voulu = ((s.x - self.x) / 150.0).clamp(-1.2, 1.2);
                self.a += (voulu - self.a) * (dt * 4.0).min(1.0);
            }
        }
        let v = 300.0 * self.a.cos();
        let avant = self.descente;
        self.descente += v * dt;
        self.x = (self.x + self.a.sin() * 300.0 * dt).clamp(10.0, L - 10.0);
        if let Some(&(px, py)) = self.portes.get(self.prochaine) {
            let y = py - 120.0;
            if avant < y && self.descente >= y {
                if (self.x - px).abs() > 45.0 {
                    self.penalites += 1;
                }
                self.prochaine += 1;
            }
        }
        for a in &self.arbres {
            if (a.1 - (self.descente + 120.0)).abs() < 10.0 && (a.0 - self.x).abs() < 14.0 {
                self.chute = 1.0;
                self.descente += 30.0;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 250, 255));
        let cam = self.descente;
        for a in &self.arbres {
            let y = a.1 - cam;
            if y > -30.0 && y < H + 30.0 {
                t.poly(&[(a.0, y - 24.0), (a.0 + 12.0, y), (a.0 - 12.0, y)], rgb(30, 110, 60));
                t.rect(a.0 - 2.0, y, 4.0, 6.0, rgb(100, 60, 30));
            }
        }
        for (k, (px, py)) in self.portes.iter().enumerate() {
            let y = py - cam;
            if y > -30.0 && y < H + 30.0 {
                let c = if k % 2 == 0 { rgb(220, 40, 40) } else { rgb(40, 80, 230) };
                let c = if k < self.prochaine { c.linear_multiply(0.4) } else { c };
                for dx in [-45.0, 45.0] {
                    t.trait_(px + dx, y, px + dx, y - 22.0, 2.0, gris(60));
                    t.poly(&[(px + dx, y - 22.0), (px + dx + 12.0 * dx.signum() * -1.0, y - 17.0), (px + dx, y - 12.0)], c);
                }
            }
        }
        let y = 120.0;
        let (c, s) = (self.a.cos(), self.a.sin());
        for dx in [-5.0, 5.0] {
            t.trait_(self.x + dx - s * 16.0, y - c * 16.0, self.x + dx + s * 16.0, y + c * 16.0, 3.0, rgb(255, 120, 0));
        }
        t.rond(self.x, y - 6.0, 7.0, if self.chute > 0.0 { rgb(255, 0, 0) } else { rgb(50, 50, 160) });
        t.texte_g(10.0, 20.0, &format!("Porte {}/{} · {:.1} s + {} × 5 s", self.prochaine.min(NB_PORTES), NB_PORTES, self.temps, self.penalites), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        if self.fini() { (1000.0 - (self.temps + self.penalites as f32 * 5.0) * 10.0).max(0.0) as i64 } else { 0 }
    }
    fn fini(&self) -> bool {
        self.prochaine >= NB_PORTES
    }
    fn etat(&self) -> String {
        format!("Temps total {:.1} s", self.temps + self.penalites as f32 * 5.0)
    }
}

// ---------------- Luge ----------------

pub struct Luge {
    x: f32,
    descente: f32,
    v: f32,
    etoiles: Vec<(f32, f32)>,
    score: i64,
    temps: f32,
    usure: f32,
}

fn centre_piste(y: f32) -> f32 {
    320.0 + (y * 0.004).sin() * 150.0 + (y * 0.011).sin() * 60.0
}

fn largeur_piste(y: f32) -> f32 {
    (140.0 - y / 400.0).max(70.0)
}

impl Luge {
    pub fn new() -> Self {
        Luge { x: 320.0, descente: 0.0, v: 200.0, etoiles: vec![], score: 0, temps: 0.0, usure: 1.0 }
    }
}

impl Jeu for Luge {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.x += e.solo.ax() * 320.0 * dt;
        if e.solo.ax() == 0.0 {
            if let Some(s) = e.souris {
                self.x += (s.x - self.x).clamp(-320.0 * dt, 320.0 * dt);
            }
        }
        let y = self.descente + 100.0;
        let c = centre_piste(y);
        let w = largeur_piste(y);
        if (self.x - c).abs() > w {
            self.v = (self.v - 300.0 * dt).max(80.0);
            self.usure -= dt * 0.25;
            self.x = self.x.clamp(c - w - 10.0, c + w + 10.0);
        } else {
            self.v = (self.v + 25.0 * dt).min(520.0);
        }
        self.descente += self.v * dt;
        if rnd() < dt * 1.5 {
            let yy = self.descente + H + 20.0;
            self.etoiles.push((centre_piste(yy) + entre(-0.8, 0.8) * largeur_piste(yy), yy));
        }
        let moi = (self.x, self.descente + 100.0);
        let avant = self.etoiles.len();
        self.etoiles.retain(|s| dist(*s, moi) > 18.0 && s.1 > moi.1 - 120.0);
        self.score += ((avant - self.etoiles.len()) as i64) * 25;
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(235, 245, 255));
        let mut g = vec![];
        let mut d = vec![];
        for i in 0..=40 {
            let ys = i as f32 * 10.0;
            let y = self.descente + ys;
            let c = centre_piste(y);
            let w = largeur_piste(y);
            g.push((c - w, ys));
            d.push((c + w, ys));
        }
        for i in 0..40 {
            t.poly(&[g[i], d[i], d[i + 1], g[i + 1]], rgb(180, 215, 245));
        }
        t.ligne(&g, 5.0, rgb(40, 90, 200));
        t.ligne(&d, 5.0, rgb(40, 90, 200));
        for s in &self.etoiles {
            t.texte(s.0, s.1 - self.descente, "⭐", 18.0, Color32::from_rgb(255, 200, 0));
        }
        t.rect_rond(self.x - 10.0, 88.0, 20.0, 28.0, 5.0, rgb(200, 40, 40));
        t.rond(self.x, 92.0, 7.0, rgb(250, 210, 170));
        t.texte_g(10.0, 20.0, &format!("{:.0} km/h · {:.0} m", self.v * 0.3, self.descente / 10.0), 16.0, Color32::BLACK);
        t.jauge(10.0, 36.0, 100.0, 6.0, self.usure, rgb(80, 200, 80));
    }
    fn score(&self) -> i64 {
        self.score + (self.descente / 100.0) as i64
    }
    fn fini(&self) -> bool {
        self.usure <= 0.0
    }
    fn etat(&self) -> String {
        "La barre verte = ta luge : elle s'use sur les bords".into()
    }
}

// ---------------- Catapulte ----------------

const COL: usize = 12;
const LIG: usize = 14;
const CASE: f32 = 16.0;
const X0: f32 = 380.0;

pub struct Catapulte {
    /// blocs[colonne][ligne depuis le bas] : 0 vide, 1 bois, 2 pierre, 3 roi
    blocs: Vec<Vec<u8>>,
    boulet: Option<((f32, f32), (f32, f32))>,
    vise: (f32, f32),
    tension: f32,
    tire: bool,
    reste: u32,
    niveau: u32,
    score: i64,
    perdu: bool,
}

impl Catapulte {
    pub fn new() -> Self {
        let mut c = Catapulte { blocs: vec![], boulet: None, vise: (300.0, 200.0), tension: 0.0, tire: false, reste: 3, niveau: 0, score: 0, perdu: false };
        c.niveau_suivant();
        c
    }
    fn niveau_suivant(&mut self) {
        self.niveau += 1;
        self.reste = 3;
        self.blocs = vec![vec![0; LIG]; COL];
        let tours = 1 + (self.niveau as usize).min(3);
        for k in 0..tours {
            let c0 = 1 + k * (COL - 2) / tours;
            let haut = 4 + de(4 + self.niveau as usize).min(9);
            for c in c0..(c0 + 2).min(COL) {
                for l in 0..haut {
                    self.blocs[c][l] = if l % 3 == 0 && self.niveau > 1 { 2 } else { 1 };
                }
            }
            self.blocs[c0][haut] = 3;
        }
    }
    fn rois(&self) -> usize {
        self.blocs.iter().flatten().filter(|b| **b == 3).count()
    }
    fn tomber(&mut self) {
        for col in &mut self.blocs {
            let pleins: Vec<u8> = col.iter().copied().filter(|b| *b != 0).collect();
            for (l, b) in col.iter_mut().enumerate() {
                *b = pleins.get(l).copied().unwrap_or(0);
            }
        }
    }
}

impl Jeu for Catapulte {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let depart = (70.0, 300.0);
        if let Some(s) = e.souris {
            self.vise = (s.x, s.y);
        }
        if self.boulet.is_none() && self.reste > 0 {
            if e.tenu || e.solo.a {
                self.tire = true;
                self.tension = (self.tension + dt * 0.8).min(1.0);
            } else if self.tire {
                self.tire = false;
                let a = (self.vise.1 - depart.1).atan2(self.vise.0 - depart.0);
                let v = 250.0 + 450.0 * self.tension;
                self.boulet = Some((depart, (a.cos() * v, a.sin() * v)));
                self.tension = 0.0;
                self.reste -= 1;
            }
        }
        if let Some((mut p, mut v)) = self.boulet {
            v.1 += 400.0 * dt;
            p.0 += v.0 * dt;
            p.1 += v.1 * dt;
            let mut fin = p.1 > 360.0 || p.0 > L + 10.0;
            let c = ((p.0 - X0) / CASE).floor();
            let l = ((360.0 - p.1) / CASE).floor();
            if c >= 0.0 && (c as usize) < COL && l >= 0.0 && (l as usize) < LIG {
                let (c, l) = (c as usize, l as usize);
                if self.blocs[c][l] != 0 {
                    // casse autour
                    for dc in -1i32..=1 {
                        for dl in -1i32..=1 {
                            let (cc, ll) = (c as i32 + dc, l as i32 + dl);
                            if cc >= 0 && (cc as usize) < COL && ll >= 0 && (ll as usize) < LIG {
                                let b = &mut self.blocs[cc as usize][ll as usize];
                                if *b == 1 || *b == 3 || (*b == 2 && dc == 0 && dl == 0) {
                                    self.score += if *b == 3 { 100 } else { 10 };
                                    *b = 0;
                                }
                            }
                        }
                    }
                    // une tour sans appui fait tomber le roi
                    self.tomber();
                    fin = true;
                }
            }
            self.boulet = if fin { None } else { Some((p, v)) };
            if fin {
                if self.rois() == 0 {
                    self.score += self.reste as i64 * 50;
                    self.niveau_suivant();
                } else if self.reste == 0 {
                    self.perdu = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(170, 210, 250));
        t.rect(0.0, 360.0, L, 40.0, rgb(100, 160, 70));
        for (c, col) in self.blocs.iter().enumerate() {
            for (l, b) in col.iter().enumerate() {
                let x = X0 + c as f32 * CASE;
                let y = 360.0 - (l + 1) as f32 * CASE;
                match b {
                    1 => t.rect(x + 0.5, y + 0.5, CASE - 1.0, CASE - 1.0, rgb(190, 140, 80)),
                    2 => t.rect(x + 0.5, y + 0.5, CASE - 1.0, CASE - 1.0, gris(140)),
                    3 => {
                        t.rond(x + 8.0, y + 9.0, 7.0, rgb(250, 210, 170));
                        t.poly(&[(x + 2.0, y + 3.0), (x + 14.0, y + 3.0), (x + 12.0, y - 4.0), (x + 8.0, y), (x + 4.0, y - 4.0)], rgb(255, 210, 0));
                    }
                    _ => {}
                }
            }
        }
        // catapulte
        t.rect(40.0, 330.0, 60.0, 20.0, rgb(110, 70, 30));
        t.rond(50.0, 352.0, 8.0, gris(40));
        t.rond(90.0, 352.0, 8.0, gris(40));
        let a = (self.vise.1 - 300.0).atan2(self.vise.0 - 70.0);
        t.trait_(70.0, 330.0, 70.0 + a.cos() * 40.0, 300.0 + a.sin() * 40.0, 5.0, rgb(140, 90, 40));
        if self.tire {
            t.jauge(30.0, 370.0, 80.0, 8.0, self.tension, rgb(255, 100, 0));
        }
        if let Some((p, _)) = self.boulet {
            t.rond(p.0, p.1, 7.0, gris(40));
        }
        t.texte_g(10.0, 20.0, &format!("Niveau {} · boulets {} · rois debout {}", self.niveau, self.reste, self.rois()), 16.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.perdu
    }
}

// ---------------- Bombes dans le labyrinthe ----------------

const GW: usize = 15;
const GH: usize = 11;

#[derive(Clone)]
struct Poseur {
    x: f32,
    y: f32,
    vivant: bool,
    portee: i32,
    max: u32,
    humain: bool,
    cible: Option<(i32, i32)>,
    couleur: Color32,
}

pub struct Bombes {
    /// 0 vide, 1 mur fixe, 2 caisse, 3 bonus portée, 4 bonus bombe
    grille: Vec<Vec<u8>>,
    bombes: Vec<(i32, i32, f32, i32, usize)>,
    flammes: Vec<(i32, i32, f32)>,
    joueurs: Vec<Poseur>,
    manches: [u32; 4],
    pause: f32,
}

impl Bombes {
    pub fn new() -> Self {
        let mut b = Bombes { grille: vec![], bombes: vec![], flammes: vec![], joueurs: vec![], manches: [0; 4], pause: 0.0 };
        b.manche();
        b
    }
    fn manche(&mut self) {
        let mut g = vec![vec![0u8; GW]; GH];
        for (y, ligne) in g.iter_mut().enumerate() {
            for (x, c) in ligne.iter_mut().enumerate() {
                if x == 0 || y == 0 || x == GW - 1 || y == GH - 1 || (x % 2 == 0 && y % 2 == 0) {
                    *c = 1;
                } else if rnd() < 0.6 {
                    *c = 2;
                }
            }
        }
        let coins = [(1, 1), (GW - 2, GH - 2), (GW - 2, 1), (1, GH - 2)];
        for &(cx, cy) in &coins {
            for (dx, dy) in [(0i32, 0i32), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = ((cx as i32 + dx) as usize, (cy as i32 + dy) as usize);
                if g[y][x] == 2 {
                    g[y][x] = 0;
                }
            }
        }
        self.grille = g;
        let couleurs = [rgb(255, 90, 140), rgb(80, 160, 255), rgb(255, 200, 60), rgb(120, 220, 120)];
        self.joueurs = coins.iter().enumerate().map(|(k, &(x, y))| Poseur { x: x as f32, y: y as f32, vivant: true, portee: 2, max: 1, humain: k < 2, cible: None, couleur: couleurs[k] }).collect();
        self.bombes.clear();
        self.flammes.clear();
    }
    fn libre(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < GW && (y as usize) < GH && !matches!(self.grille[y as usize][x as usize], 1 | 2) && !self.bombes.iter().any(|b| b.0 == x && b.1 == y)
    }
    fn danger(&self, x: i32, y: i32) -> bool {
        self.flammes.iter().any(|f| f.0 == x && f.1 == y) || self.bombes.iter().any(|b| (b.0 == x && (b.1 - y).abs() <= b.3) || (b.1 == y && (b.0 - x).abs() <= b.3))
    }
}

impl Jeu for Bombes {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.manche();
            }
            return;
        }
        let cmds = [e.j1, e.j2];
        for k in 0..self.joueurs.len() {
            if !self.joueurs[k].vivant {
                continue;
            }
            let (cx, cy) = (self.joueurs[k].x.round() as i32, self.joueurs[k].y.round() as i32);
            let (dir, poser) = if self.joueurs[k].humain {
                let m = cmds[k];
                ((m.ax() as i32, if m.ax() != 0.0 { 0 } else { m.ay() as i32 }), m.action())
            } else {
                // robot : fuit le danger, sinon va vers une caisse et pose une bombe
                let mut dir = (0, 0);
                let mut poser = false;
                if self.danger(cx, cy) {
                    for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if self.libre(cx + d.0, cy + d.1) && !self.danger(cx + d.0, cy + d.1) {
                            dir = d;
                            break;
                        }
                    }
                    if dir == (0, 0) {
                        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            if self.libre(cx + d.0, cy + d.1) {
                                dir = d;
                                break;
                            }
                        }
                    }
                } else {
                    let caisse = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| {
                        let (x, y) = (cx + d.0, cy + d.1);
                        self.grille[y as usize][x as usize] == 2
                    });
                    let ennemi = self.joueurs.iter().enumerate().any(|(j, p)| j != k && p.vivant && (p.x.round() as i32 - cx).abs() + (p.y.round() as i32 - cy).abs() <= 2);
                    let posees = self.bombes.iter().filter(|b| b.4 == k).count() as u32;
                    if (caisse || ennemi) && posees < self.joueurs[k].max && rnd() < 0.05 {
                        poser = true;
                    } else if rnd() < 0.03 || self.joueurs[k].cible.is_none() {
                        let d = [(1, 0), (-1, 0), (0, 1), (0, -1)][de(4)];
                        self.joueurs[k].cible = Some(d);
                    }
                    if let Some(d) = self.joueurs[k].cible {
                        if self.libre(cx + d.0, cy + d.1) && !self.danger(cx + d.0, cy + d.1) {
                            dir = d;
                        } else {
                            self.joueurs[k].cible = None;
                        }
                    }
                }
                (dir, poser)
            };
            let posees = self.bombes.iter().filter(|b| b.4 == k).count() as u32;
            if poser && posees < self.joueurs[k].max && !self.bombes.iter().any(|b| b.0 == cx && b.1 == cy) {
                let portee = self.joueurs[k].portee;
                self.bombes.push((cx, cy, 2.2, portee, k));
            }
            let v = 5.0 * dt;
            let p = &mut self.joueurs[k];
            if dir.0 != 0 {
                p.y += (cy as f32 - p.y).clamp(-v, v);
                let nx = cx + dir.0;
                let peut = self.grille[cy as usize][nx as usize] != 1 && self.grille[cy as usize][nx as usize] != 2 && !self.bombes.iter().any(|b| b.0 == nx && b.1 == cy);
                let p = &mut self.joueurs[k];
                if peut || (p.x - cx as f32) * (dir.0 as f32) < 0.0 {
                    p.x += dir.0 as f32 * v;
                } else {
                    p.x += (cx as f32 - p.x).clamp(-v, v);
                }
            } else if dir.1 != 0 {
                p.x += (cx as f32 - p.x).clamp(-v, v);
                let ny = cy + dir.1;
                let peut = self.grille[ny as usize][cx as usize] != 1 && self.grille[ny as usize][cx as usize] != 2 && !self.bombes.iter().any(|b| b.0 == cx && b.1 == ny);
                let p = &mut self.joueurs[k];
                if peut || (p.y - cy as f32) * (dir.1 as f32) < 0.0 {
                    p.y += dir.1 as f32 * v;
                } else {
                    p.y += (cy as f32 - p.y).clamp(-v, v);
                }
            }
            let p = &mut self.joueurs[k];
            let (cx, cy) = (p.x.round() as usize, p.y.round() as usize);
            match self.grille[cy][cx] {
                3 => {
                    p.portee += 1;
                    self.grille[cy][cx] = 0;
                }
                4 => {
                    p.max += 1;
                    self.grille[cy][cx] = 0;
                }
                _ => {}
            }
        }
        // bombes
        for b in &mut self.bombes {
            b.2 -= dt;
        }
        while let Some(i) = self.bombes.iter().position(|b| b.2 <= 0.0) {
            let (bx, by, _, portee, _) = self.bombes.remove(i);
            self.flammes.push((bx, by, 0.5));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                for r in 1..=portee {
                    let (x, y) = (bx + dx * r, by + dy * r);
                    let c = self.grille[y as usize][x as usize];
                    if c == 1 {
                        break;
                    }
                    self.flammes.push((x, y, 0.5));
                    if let Some(autre) = self.bombes.iter_mut().find(|b| b.0 == x && b.1 == y) {
                        autre.2 = 0.0;
                    }
                    if c == 2 {
                        self.grille[y as usize][x as usize] = if rnd() < 0.2 { 3 } else if rnd() < 0.2 { 4 } else { 0 };
                        break;
                    }
                }
            }
        }
        for f in &mut self.flammes {
            f.2 -= dt;
        }
        self.flammes.retain(|f| f.2 > 0.0);
        for p in &mut self.joueurs {
            if p.vivant && self.flammes.iter().any(|f| f.0 == p.x.round() as i32 && f.1 == p.y.round() as i32) {
                p.vivant = false;
            }
        }
        let vivants: Vec<usize> = (0..self.joueurs.len()).filter(|k| self.joueurs[*k].vivant).collect();
        if vivants.len() <= 1 {
            if let Some(&k) = vivants.first() {
                self.manches[k] += 1;
            }
            self.pause = 2.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        let c = 34.0;
        let ox = (L - GW as f32 * c) / 2.0;
        let oy = 20.0;
        t.fond(rgb(40, 110, 60));
        for (y, ligne) in self.grille.iter().enumerate() {
            for (x, v) in ligne.iter().enumerate() {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                match v {
                    1 => t.rect(px, py, c, c, gris(110)),
                    2 => t.rect_rond(px + 2.0, py + 2.0, c - 4.0, c - 4.0, 3.0, rgb(170, 110, 60)),
                    3 => t.texte(px + c / 2.0, py + c / 2.0, "🔥", 18.0, Color32::WHITE),
                    4 => t.texte(px + c / 2.0, py + c / 2.0, "💣", 18.0, Color32::WHITE),
                    _ => {}
                }
            }
        }
        for b in &self.bombes {
            let r = 11.0 + (b.2 * 10.0).sin() * 2.0;
            t.rond(ox + b.0 as f32 * c + c / 2.0, oy + b.1 as f32 * c + c / 2.0, r, gris(20));
        }
        for f in &self.flammes {
            t.rect_rond(ox + f.0 as f32 * c + 3.0, oy + f.1 as f32 * c + 3.0, c - 6.0, c - 6.0, 6.0, rgb(255, 160, 30));
        }
        for p in &self.joueurs {
            if p.vivant {
                t.rond(ox + p.x * c + c / 2.0, oy + p.y * c + c / 2.0, 12.0, p.couleur);
                t.rond(ox + p.x * c + c / 2.0 - 4.0, oy + p.y * c + c / 2.0 - 3.0, 2.5, Color32::BLACK);
                t.rond(ox + p.x * c + c / 2.0 + 4.0, oy + p.y * c + c / 2.0 - 3.0, 2.5, Color32::BLACK);
            }
        }
        let noms = ["J1", "J2", "Robot", "Robot"];
        for k in 0..4 {
            t.texte_g(10.0 + k as f32 * 160.0, 393.0, &format!("{} : {} manche(s)", noms[k], self.manches[k]), 13.0, self.joueurs[k].couleur);
        }
    }
    fn score(&self) -> i64 {
        self.manches[0] as i64
    }
    fn fini(&self) -> bool {
        self.manches.iter().any(|m| *m >= 3)
    }
    fn etat(&self) -> String {
        "Premier à 3 manches".into()
    }
}

// ---------------- Robots sumo ----------------

pub struct Sumo {
    r: [(f32, f32); 2],
    v: [(f32, f32); 2],
    elan: [f32; 2],
    points: [u32; 2],
    j2_humain: bool,
    pause: f32,
}

const ARENE: f32 = 170.0;

impl Sumo {
    pub fn new() -> Self {
        Sumo { r: [(220.0, 200.0), (420.0, 200.0)], v: [(0.0, 0.0); 2], elan: [0.0; 2], points: [0; 2], j2_humain: false, pause: 0.0 }
    }
}

impl Jeu for Sumo {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.r = [(220.0, 200.0), (420.0, 200.0)];
                self.v = [(0.0, 0.0); 2];
            }
            return;
        }
        if e.j2.ax() != 0.0 || e.j2.ay() != 0.0 {
            self.j2_humain = true;
        }
        for k in 0..2 {
            self.elan[k] -= dt;
            let (mut ax, mut ay, mut dash) = if k == 0 { (e.j1.ax(), e.j1.ay(), e.j1.action()) } else { (e.j2.ax(), e.j2.ay(), e.j2.action()) };
            if k == 1 && !self.j2_humain {
                let (dx, dy) = (self.r[0].0 - self.r[1].0, self.r[0].1 - self.r[1].1);
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                // reste vers le centre si au bord
                let (cx, cy) = (320.0 - self.r[1].0, 200.0 - self.r[1].1);
                let bord = dist(self.r[1], (320.0, 200.0)) / ARENE;
                ax = dx / n * (1.0 - bord) + cx / ARENE * bord * 2.0;
                ay = dy / n * (1.0 - bord) + cy / ARENE * bord * 2.0;
                dash = n < 90.0 && rnd() < 0.03;
            }
            let acc = 500.0;
            self.v[k].0 += ax * acc * dt;
            self.v[k].1 += ay * acc * dt;
            if dash && self.elan[k] <= 0.0 {
                let n = (ax * ax + ay * ay).sqrt().max(0.01);
                self.v[k].0 += ax / n * 380.0;
                self.v[k].1 += ay / n * 380.0;
                self.elan[k] = 1.2;
            }
            self.v[k].0 *= 0.97f32.powf(dt * 60.0);
            self.v[k].1 *= 0.97f32.powf(dt * 60.0);
            self.r[k].0 += self.v[k].0 * dt;
            self.r[k].1 += self.v[k].1 * dt;
        }
        let d = dist(self.r[0], self.r[1]);
        if d < 48.0 && d > 0.01 {
            let n = ((self.r[1].0 - self.r[0].0) / d, (self.r[1].1 - self.r[0].1) / d);
            let rel = (self.v[0].0 - self.v[1].0) * n.0 + (self.v[0].1 - self.v[1].1) * n.1;
            if rel > 0.0 {
                self.v[0].0 -= rel * n.0;
                self.v[0].1 -= rel * n.1;
                self.v[1].0 += rel * n.0;
                self.v[1].1 += rel * n.1;
            }
            let p = (48.0 - d) / 2.0;
            self.r[0].0 -= n.0 * p;
            self.r[0].1 -= n.1 * p;
            self.r[1].0 += n.0 * p;
            self.r[1].1 += n.1 * p;
        }
        for k in 0..2 {
            if dist(self.r[k], (320.0, 200.0)) > ARENE + 10.0 {
                self.points[1 - k] += 1;
                self.pause = 1.5;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 40));
        t.rond(320.0, 200.0, ARENE + 24.0, rgb(240, 240, 240));
        t.rond(320.0, 200.0, ARENE + 20.0, rgb(200, 170, 120));
        t.trait_(290.0, 180.0, 290.0, 220.0, 3.0, rgb(120, 90, 60));
        t.trait_(350.0, 180.0, 350.0, 220.0, 3.0, rgb(120, 90, 60));
        let c = [rgb(230, 60, 90), rgb(60, 130, 230)];
        for k in 0..2 {
            let (x, y) = self.r[k];
            t.rect_rond(x - 24.0, y - 24.0, 48.0, 48.0, 8.0, c[k]);
            t.rect(x - 14.0, y - 10.0, 28.0, 8.0, gris(20));
            t.rond(x - 7.0, y - 6.0, 3.0, rgb(255, 255, 100));
            t.rond(x + 7.0, y - 6.0, 3.0, rgb(255, 255, 100));
            if self.elan[k] <= 0.0 {
                t.cercle(x, y, 30.0, 1.5, Color32::from_white_alpha(80));
            }
        }
        t.texte(100.0, 30.0, &format!("Rouge {}", self.points[0]), 24.0, c[0]);
        t.texte(540.0, 30.0, &format!("Bleu {}", self.points[1]), 24.0, c[1]);
    }
    fn score(&self) -> i64 {
        self.points[0] as i64
    }
    fn fini(&self) -> bool {
        self.points[0] >= 5 || self.points[1] >= 5
    }
    fn etat(&self) -> String {
        if self.j2_humain { "À deux".into() } else { "Contre l'ordi".into() }
    }
}

// ---------------- Ballon prisonnier ----------------

pub struct Prisonnier {
    j: [(f32, f32); 2],
    balle: (f32, f32),
    vb: (f32, f32),
    tenue: Option<usize>,
    lanceur: Option<usize>,
    points: [u32; 2],
    j2_humain: bool,
    attente: f32,
}

impl Prisonnier {
    pub fn new() -> Self {
        Prisonnier { j: [(150.0, 200.0), (490.0, 200.0)], balle: (320.0, 200.0), vb: (0.0, 0.0), tenue: None, lanceur: None, points: [0; 2], j2_humain: false, attente: 0.0 }
    }
}

impl Jeu for Prisonnier {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if e.j2.ax() != 0.0 || e.j2.ay() != 0.0 {
            self.j2_humain = true;
        }
        self.attente -= dt;
        for k in 0..2 {
            let (mut ax, mut ay, mut tir) = if k == 0 { (e.j1.ax(), e.j1.ay(), e.j1.action()) } else { (e.j2.ax(), e.j2.ay(), e.j2.action()) };
            if k == 1 && !self.j2_humain {
                if self.tenue == Some(1) {
                    ay = (self.j[0].1 - self.j[1].1).signum() * 0.5;
                    ax = 0.0;
                    tir = self.attente <= 0.0;
                } else if self.tenue.is_none() && self.balle.0 > 320.0 {
                    ax = (self.balle.0 - self.j[1].0).clamp(-1.0, 1.0);
                    ay = (self.balle.1 - self.j[1].1).clamp(-1.0, 1.0);
                } else {
                    // esquive
                    ay = if (self.balle.1 - self.j[1].1).abs() < 40.0 { -(self.balle.1 - self.j[1].1).signum() } else { 0.0 };
                    ax = (520.0 - self.j[1].0).clamp(-1.0, 1.0) * 0.5;
                }
            }
            let p = &mut self.j[k];
            p.0 += ax * 230.0 * dt;
            p.1 += ay * 230.0 * dt;
            let (min, max) = if k == 0 { (20.0, 300.0) } else { (340.0, 620.0) };
            p.0 = p.0.clamp(min, max);
            p.1 = p.1.clamp(20.0, H - 20.0);
            if self.tenue == Some(k) && tir {
                let dir = if k == 0 { 1.0 } else { -1.0 };
                let cible = self.j[1 - k];
                let dy = (cible.1 - self.j[k].1) / 300.0;
                self.vb = (dir * 520.0, dy * 520.0);
                self.balle = (self.j[k].0 + dir * 20.0, self.j[k].1);
                self.tenue = None;
                self.lanceur = Some(k);
            }
        }
        if let Some(k) = self.tenue {
            self.balle = (self.j[k].0 + if k == 0 { 16.0 } else { -16.0 }, self.j[k].1);
            return;
        }
        self.balle.0 += self.vb.0 * dt;
        self.balle.1 += self.vb.1 * dt;
        self.vb.0 *= 0.99;
        self.vb.1 *= 0.99;
        if self.balle.1 < 8.0 || self.balle.1 > H - 8.0 {
            self.vb.1 = -self.vb.1;
            self.balle.1 = self.balle.1.clamp(8.0, H - 8.0);
        }
        if self.balle.0 < 8.0 || self.balle.0 > L - 8.0 {
            self.vb.0 = -self.vb.0 * 0.5;
            self.balle.0 = self.balle.0.clamp(8.0, L - 8.0);
            self.lanceur = None;
        }
        let vitesse = (self.vb.0 * self.vb.0 + self.vb.1 * self.vb.1).sqrt();
        if vitesse < 120.0 {
            self.lanceur = None;
        }
        for k in 0..2 {
            if dist(self.balle, self.j[k]) < 22.0 {
                match self.lanceur {
                    Some(l) if l != k => {
                        self.points[l] += 1;
                        self.lanceur = None;
                        self.vb = (0.0, 0.0);
                        self.tenue = Some(k);
                        self.attente = 0.8;
                    }
                    None => {
                        self.tenue = Some(k);
                        self.attente = 0.6;
                    }
                    _ => {}
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(200, 120, 70));
        t.trait_(320.0, 0.0, 320.0, H, 4.0, Color32::WHITE);
        t.cadre(4.0, 4.0, L - 8.0, H - 8.0, 3.0, Color32::WHITE);
        let c = [rgb(230, 50, 80), rgb(50, 110, 230)];
        for k in 0..2 {
            t.rond(self.j[k].0, self.j[k].1, 16.0, c[k]);
            t.rond(self.j[k].0, self.j[k].1 - 4.0, 7.0, rgb(250, 210, 170));
        }
        t.rond(self.balle.0, self.balle.1, 8.0, rgb(255, 230, 50));
        t.texte(160.0, 25.0, &self.points[0].to_string(), 26.0, c[0]);
        t.texte(480.0, 25.0, &self.points[1].to_string(), 26.0, c[1]);
    }
    fn score(&self) -> i64 {
        self.points[0] as i64
    }
    fn fini(&self) -> bool {
        self.points[0] >= 5 || self.points[1] >= 5
    }
}

// ---------------- Astéroïdes ----------------

pub struct Asteroides {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    a: f32,
    tirs: Vec<(f32, f32, f32, f32, f32)>,
    rochers: Vec<(f32, f32, f32, f32, f32, Vec<f32>)>,
    vies: u32,
    invincible: f32,
    score: i64,
    vague: u32,
    pousse: bool,
}

impl Asteroides {
    pub fn new() -> Self {
        let mut a = Asteroides { x: 320.0, y: 200.0, vx: 0.0, vy: 0.0, a: -PI / 2.0, tirs: vec![], rochers: vec![], vies: 3, invincible: 2.0, score: 0, vague: 0, pousse: false };
        a.vague_suivante();
        a
    }
    fn rocher(x: f32, y: f32, r: f32) -> (f32, f32, f32, f32, f32, Vec<f32>) {
        let a = entre(0.0, TAU);
        let v = entre(30.0, 90.0) * 40.0 / r;
        (x, y, a.cos() * v, a.sin() * v, r, (0..10).map(|_| entre(0.75, 1.15)).collect())
    }
    fn vague_suivante(&mut self) {
        self.vague += 1;
        for _ in 0..3 + self.vague {
            let (x, y) = if rnd() < 0.5 { (entre(0.0, L), 0.0) } else { (0.0, entre(0.0, H)) };
            self.rochers.push(Self::rocher(x, y, 40.0));
        }
    }
}

impl Jeu for Asteroides {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.invincible -= dt;
        self.a += e.solo.ax() * 4.0 * dt;
        self.pousse = e.solo.h;
        if self.pousse {
            self.vx += self.a.cos() * 260.0 * dt;
            self.vy += self.a.sin() * 260.0 * dt;
        }
        self.vx *= 0.995;
        self.vy *= 0.995;
        self.x = (self.x + self.vx * dt).rem_euclid(L);
        self.y = (self.y + self.vy * dt).rem_euclid(H);
        if e.solo.action() || e.clic {
            self.tirs.push((self.x, self.y, self.a.cos() * 480.0 + self.vx, self.a.sin() * 480.0 + self.vy, 1.0));
        }
        for t in &mut self.tirs {
            t.0 = (t.0 + t.2 * dt).rem_euclid(L);
            t.1 = (t.1 + t.3 * dt).rem_euclid(H);
            t.4 -= dt;
        }
        for r in &mut self.rochers {
            r.0 = (r.0 + r.2 * dt).rem_euclid(L);
            r.1 = (r.1 + r.3 * dt).rem_euclid(H);
        }
        let mut nouveaux = vec![];
        for t in &mut self.tirs {
            if let Some(i) = self.rochers.iter().position(|r| dist((t.0, t.1), (r.0, r.1)) < r.4) {
                let r = self.rochers.remove(i);
                t.4 = 0.0;
                self.score += match r.4 as i32 {
                    40 => 20,
                    20 => 50,
                    _ => 100,
                };
                if r.4 > 12.0 {
                    nouveaux.push(Self::rocher(r.0, r.1, r.4 / 2.0));
                    nouveaux.push(Self::rocher(r.0, r.1, r.4 / 2.0));
                }
            }
        }
        self.rochers.extend(nouveaux);
        self.tirs.retain(|t| t.4 > 0.0);
        if self.invincible <= 0.0 && self.rochers.iter().any(|r| dist((self.x, self.y), (r.0, r.1)) < r.4 + 8.0) {
            self.vies = self.vies.saturating_sub(1);
            self.invincible = 2.5;
            self.x = 320.0;
            self.y = 200.0;
            self.vx = 0.0;
            self.vy = 0.0;
        }
        if self.rochers.is_empty() {
            self.vague_suivante();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(Color32::BLACK);
        let vert = rgb(140, 255, 160);
        for r in &self.rochers {
            let pts: Vec<(f32, f32)> = r.5.iter().enumerate().map(|(k, f)| {
                let a = k as f32 / r.5.len() as f32 * TAU;
                (r.0 + a.cos() * r.4 * f, r.1 + a.sin() * r.4 * f)
            }).collect();
            t.boucle(&pts, 1.5, Color32::WHITE);
        }
        for tir in &self.tirs {
            t.rond(tir.0, tir.1, 2.0, vert);
        }
        if self.invincible <= 0.0 || (self.invincible * 10.0) as i32 % 2 == 0 {
            let (c, s) = (self.a.cos(), self.a.sin());
            let p = |l: f32, w: f32| (self.x + c * l - s * w, self.y + s * l + c * w);
            t.boucle(&[p(14.0, 0.0), p(-10.0, 9.0), p(-6.0, 0.0), p(-10.0, -9.0)], 2.0, vert);
            if self.pousse {
                t.ligne(&[p(-8.0, 4.0), p(-18.0, 0.0), p(-8.0, -4.0)], 2.0, rgb(255, 160, 60));
            }
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
    fn etat(&self) -> String {
        format!("❤ {} · vague {}", self.vies, self.vague)
    }
}

// ---------------- Sous-marin ----------------

pub struct SousMarin {
    y: f32,
    air: f32,
    mines: Vec<(f32, f32, f32)>,
    bulles: Vec<(f32, f32)>,
    torpilles: Vec<(f32, f32)>,
    temps: f32,
    score: i64,
    mort: bool,
}

impl SousMarin {
    pub fn new() -> Self {
        SousMarin { y: 200.0, air: 1.0, mines: vec![], bulles: vec![], torpilles: vec![], temps: 0.0, score: 0, mort: false }
    }
}

impl Jeu for SousMarin {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        let v = 150.0 + self.temps * 2.0;
        self.y += e.solo.ay() * 200.0 * dt;
        if e.solo.ay() == 0.0 {
            if let Some(s) = e.souris {
                self.y += (s.y - self.y).clamp(-200.0 * dt, 200.0 * dt);
            }
        }
        self.y = self.y.clamp(50.0, H - 30.0);
        self.air -= dt / 25.0;
        if self.y < 60.0 {
            self.air = (self.air + dt / 2.0).min(1.0);
        }
        if (e.solo.action() || e.clic) && self.torpilles.len() < 2 {
            self.torpilles.push((140.0, self.y));
        }
        for t in &mut self.torpilles {
            t.0 += 420.0 * dt;
        }
        self.torpilles.retain(|t| t.0 < L + 20.0);
        if rnd() < dt * (0.8 + self.temps / 40.0) {
            self.mines.push((L + 20.0, entre(80.0, H - 30.0), entre(0.0, TAU)));
        }
        if rnd() < dt * 0.3 {
            self.bulles.push((L + 20.0, entre(80.0, H - 30.0)));
        }
        for m in &mut self.mines {
            m.0 -= v * dt;
            m.2 += dt;
        }
        for b in &mut self.bulles {
            b.0 -= v * dt;
            b.1 -= 20.0 * dt;
        }
        let moi = (120.0, self.y);
        let avant = self.bulles.len();
        self.bulles.retain(|b| dist(*b, moi) > 24.0 && b.0 > -20.0);
        if self.bulles.len() < avant {
            self.air = (self.air + 0.3).min(1.0);
            self.score += 10;
        }
        let mut detruites = 0;
        let torpilles = &mut self.torpilles;
        self.mines.retain(|m| {
            let y = m.1 + m.2.sin() * 10.0;
            if let Some(i) = torpilles.iter().position(|t| dist(*t, (m.0, y)) < 18.0) {
                torpilles.remove(i);
                detruites += 1;
                return false;
            }
            m.0 > -20.0
        });
        self.score += detruites * 25;
        if self.mines.iter().any(|m| dist((m.0, m.1 + m.2.sin() * 10.0), moi) < 26.0) || self.air <= 0.0 {
            self.mort = true;
        }
        self.score += (dt * 10.0) as i64 + if rnd() < dt * 10.0 { 1 } else { 0 };
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(10, 50, 100));
        t.rect(0.0, 0.0, L, 50.0, rgb(120, 190, 240));
        for k in 0..16 {
            let x = (k as f32 * 45.0 - self.temps * 40.0).rem_euclid(L);
            t.poly(&[(x, H), (x + 10.0, H - 30.0 - (k % 4) as f32 * 10.0), (x + 20.0, H)], rgb(30, 120, 80));
        }
        for m in &self.mines {
            let y = m.1 + m.2.sin() * 10.0;
            t.trait_(m.0, y, m.0, H, 1.0, gris(80));
            t.rond(m.0, y, 13.0, gris(40));
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                t.trait_(m.0, y, m.0 + a.cos() * 18.0, y + a.sin() * 18.0, 2.0, gris(40));
            }
        }
        for b in &self.bulles {
            t.cercle(b.0, b.1, 10.0, 2.0, rgb(200, 240, 255));
        }
        for tp in &self.torpilles {
            t.rect_rond(tp.0 - 10.0, tp.1 - 3.0, 20.0, 6.0, 3.0, gris(200));
        }
        t.rect_rond(90.0, self.y - 12.0, 60.0, 24.0, 12.0, rgb(255, 220, 40));
        t.rect(110.0, self.y - 22.0, 14.0, 12.0, rgb(255, 220, 40));
        t.rond(135.0, self.y, 5.0, rgb(120, 200, 255));
        t.texte_g(10.0, 20.0, "Air", 14.0, Color32::BLACK);
        t.jauge(40.0, 14.0, 150.0, 12.0, self.air, if self.air < 0.3 { rgb(255, 60, 60) } else { rgb(40, 120, 255) });
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.mort
    }
    fn etat(&self) -> String {
        "Remonte à la surface pour reprendre de l'air".into()
    }
}

// ---------------- Dragon ----------------

pub struct Dragon {
    x: f32,
    y: f32,
    feu: f32,
    flammes: Vec<(f32, f32, f32, f32, f32)>,
    chateaux: Vec<(f32, f32, f32)>,
    fleches: Vec<(f32, f32, f32, f32)>,
    defile: f32,
    vies: u32,
    touche: f32,
    score: i64,
    temps: f32,
}

impl Dragon {
    pub fn new() -> Self {
        Dragon { x: 120.0, y: 150.0, feu: 1.0, flammes: vec![], chateaux: vec![], fleches: vec![], defile: 0.0, vies: 5, touche: 0.0, score: 0, temps: 0.0 }
    }
}

impl Jeu for Dragon {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.touche -= dt;
        let v = 120.0;
        self.defile += v * dt;
        self.x = (self.x + e.solo.ax() * 220.0 * dt).clamp(30.0, 400.0);
        self.y = (self.y + e.solo.ay() * 220.0 * dt).clamp(30.0, 300.0);
        if (e.solo.a || e.tenu) && self.feu > 0.0 {
            self.feu -= dt * 0.5;
            for _ in 0..3 {
                self.flammes.push((self.x + 30.0, self.y + 5.0, entre(260.0, 360.0), entre(60.0, 160.0), 0.7));
            }
        } else {
            self.feu = (self.feu + dt * 0.25).min(1.0);
        }
        for f in &mut self.flammes {
            f.0 += f.2 * dt;
            f.1 += f.3 * dt;
            f.4 -= dt;
        }
        self.flammes.retain(|f| f.4 > 0.0 && f.1 < 360.0);
        if self.chateaux.last().map(|c| c.0 - self.defile < L - 200.0).unwrap_or(true) {
            self.chateaux.push((self.defile + L + entre(0.0, 200.0), entre(60.0, 120.0), 1.0));
        }
        for c in &mut self.chateaux {
            let x = c.0 - self.defile;
            if c.2 > 0.0 {
                let touches = self.flammes.iter().filter(|f| f.0 > x - 40.0 && f.0 < x + 40.0 && f.1 > 360.0 - c.1).count();
                c.2 -= touches as f32 * dt * 0.6;
                if c.2 <= 0.0 {
                    self.score += 100;
                }
                if rnd() < dt * 0.7 && x > 0.0 && x < L {
                    let (dx, dy) = (self.x - x, self.y - (360.0 - c.1));
                    let n = (dx * dx + dy * dy).sqrt().max(1.0);
                    self.fleches.push((x, 360.0 - c.1, dx / n * 230.0, dy / n * 230.0));
                }
            }
        }
        self.chateaux.retain(|c| c.0 - self.defile > -100.0);
        for f in &mut self.fleches {
            f.0 += f.2 * dt;
            f.1 += f.3 * dt;
        }
        let moi = (self.x, self.y);
        let mut touche = false;
        self.fleches.retain(|f| {
            if dist((f.0, f.1), moi) < 22.0 {
                touche = true;
                return false;
            }
            f.0 > -10.0 && f.0 < L + 10.0 && f.1 > -10.0 && f.1 < H
        });
        if touche && self.touche <= 0.0 {
            self.vies = self.vies.saturating_sub(1);
            self.touche = 1.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(255, 170, 120));
        t.rond(520.0, 80.0, 40.0, rgb(255, 230, 150));
        t.rect(0.0, 360.0, L, 40.0, rgb(80, 120, 60));
        for c in &self.chateaux {
            let x = c.0 - self.defile;
            let couleur = if c.2 > 0.0 { gris(160) } else { gris(60) };
            t.rect(x - 35.0, 360.0 - c.1, 70.0, c.1, couleur);
            t.rect(x - 45.0, 360.0 - c.1 - 30.0, 20.0, c.1 + 30.0, couleur);
            t.rect(x + 25.0, 360.0 - c.1 - 30.0, 20.0, c.1 + 30.0, couleur);
            if c.2 > 0.0 {
                t.poly(&[(x - 48.0, 360.0 - c.1 - 30.0), (x - 35.0, 360.0 - c.1 - 55.0), (x - 22.0, 360.0 - c.1 - 30.0)], rgb(60, 80, 200));
                t.poly(&[(x + 22.0, 360.0 - c.1 - 30.0), (x + 35.0, 360.0 - c.1 - 55.0), (x + 48.0, 360.0 - c.1 - 30.0)], rgb(60, 80, 200));
                t.jauge(x - 30.0, 360.0 - c.1 - 65.0, 60.0, 5.0, c.2, rgb(255, 80, 40));
            } else {
                t.rond(x, 360.0 - c.1, 18.0, Color32::from_rgba_unmultiplied(40, 40, 40, 140));
            }
        }
        for f in &self.fleches {
            t.trait_(f.0, f.1, f.0 - f.2 * 0.05, f.1 - f.3 * 0.05, 2.0, rgb(60, 40, 20));
        }
        for f in &self.flammes {
            let a = (f.4 / 0.7 * 255.0) as u8;
            t.rond(f.0, f.1, 6.0 + (0.7 - f.4) * 14.0, Color32::from_rgba_unmultiplied(255, 120 + a / 3, 0, a));
        }
        if self.touche <= 0.0 || (self.temps * 12.0) as i32 % 2 == 0 {
            let aile = (self.temps * 8.0).sin() * 18.0;
            let (x, y) = (self.x, self.y);
            t.poly(&[(x - 10.0, y), (x + 10.0, y), (x, y - 20.0 - aile)], rgb(40, 140, 60));
            t.rect_rond(x - 28.0, y - 8.0, 50.0, 18.0, 9.0, rgb(50, 170, 70));
            t.rond(x + 28.0, y - 4.0, 10.0, rgb(50, 170, 70));
            t.rond(x + 31.0, y - 7.0, 2.5, Color32::BLACK);
            t.poly(&[(x - 28.0, y), (x - 48.0, y + 8.0), (x - 26.0, y + 6.0)], rgb(50, 170, 70));
        }
        t.texte_g(10.0, 20.0, "Feu", 14.0, Color32::BLACK);
        t.jauge(42.0, 14.0, 120.0, 12.0, self.feu, rgb(255, 100, 0));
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
