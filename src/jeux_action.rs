//! Jeux d'action originaux :
//! * 🛩 Simulateur d'avion en 3D (simple) : montagnes, lac, anneaux à traverser ;
//! * 🏎 Course vue de dessus, à deux sur le même clavier (ou contre l'ordi) ;
//! * 🎣 Jeu de pêche relaxant : lancer, attendre la touche, ramener sans casser la ligne, carnet des prises ;
//! * ⚽ Tirs au but : tire puis garde les buts, chacun son tour, contre l'ordi.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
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

fn pas(dernier: &mut Instant) -> f32 {
    let dt = dernier.elapsed().as_secs_f32().min(0.05);
    *dernier = Instant::now();
    dt
}

// ===================================================================================================
// 🛩 Simulateur d'avion
// ===================================================================================================

/// Altitude du sol (mètres) : collines, montagnes au nord, un lac au centre.
pub fn sol(x: f32, z: f32) -> f32 {
    let mut a = 35.0 + 40.0 * (x * 0.004).sin() * (z * 0.005).cos() + 25.0 * (x * 0.011 + 1.3).sin() * (z * 0.009 - 0.4).sin() + 8.0 * (x * 0.03).sin() * (z * 0.027).cos();
    // chaîne de montagnes
    let m = ((z - 2200.0) / 700.0).clamp(-1.0, 1.0);
    a += (1.0 - m * m) * (260.0 + 120.0 * (x * 0.006).sin());
    // lac
    let d = (x * x + (z - 600.0).powi(2)).sqrt();
    if d < 500.0 {
        a -= (1.0 - d / 500.0) * 90.0;
    }
    a
}

pub const EAU: f32 = 0.0;

pub struct Avion {
    pos: [f32; 3],
    cap: f32,
    tangage: f32,
    roulis: f32,
    vitesse: f32,
    gaz: f32,
    anneaux: Vec<([f32; 3], bool)>,
    crash: bool,
    dernier: Instant,
    debut: Instant,
    record: Option<f32>,
    fini: Option<f32>,
}

fn anneaux() -> Vec<([f32; 3], bool)> {
    let mut v = vec![];
    for k in 0..10 {
        let a = k as f32 * 0.9;
        let (x, z) = (a.sin() * 900.0 + k as f32 * 40.0, 300.0 + k as f32 * 260.0);
        let y = sol(x, z).max(EAU) + 90.0 + (k % 3) as f32 * 40.0;
        v.push(([x, y, z], false));
    }
    v
}

impl Avion {
    pub fn new() -> Self {
        Avion { pos: [0.0, 160.0, -600.0], cap: 0.0, tangage: 0.0, roulis: 0.0, vitesse: 60.0, gaz: 0.6, anneaux: anneaux(), crash: false, dernier: Instant::now(), debut: Instant::now(), record: charger("avion_record"), fini: None }
    }

    fn direction(&self) -> [f32; 3] {
        [self.cap.sin() * self.tangage.cos(), self.tangage.sin(), self.cap.cos() * self.tangage.cos()]
    }

    pub fn avancer(&mut self, dt: f32, (dt_tangage, dt_roulis, dgaz): (f32, f32, f32)) {
        if self.crash || self.fini.is_some() {
            return;
        }
        self.gaz = (self.gaz + dgaz * dt * 0.5).clamp(0.0, 1.0);
        self.roulis = (self.roulis + dt_roulis * dt * 1.6).clamp(-1.2, 1.2);
        if dt_roulis == 0.0 {
            self.roulis *= 1.0 - dt * 0.8; // l'avion se remet à plat
        }
        self.tangage = (self.tangage + dt_tangage * dt * 0.8).clamp(-1.0, 1.0);
        // virage dû à l'inclinaison
        self.cap += self.roulis.sin() * dt * 0.9 * (self.vitesse / 70.0);
        // vitesse : moteur, montée/descente, frottements
        let cible = 35.0 + self.gaz * 70.0 - self.tangage.sin() * 40.0;
        self.vitesse += (cible - self.vitesse) * dt * 0.5;
        if self.vitesse < 38.0 {
            self.tangage -= dt * 0.6; // décrochage : le nez tombe
        }
        let d = self.direction();
        for i in 0..3 {
            self.pos[i] += d[i] * self.vitesse * dt;
        }
        if self.pos[1] < sol(self.pos[0], self.pos[2]).max(EAU) + 2.0 {
            self.crash = true;
        }
        let p = self.pos;
        for (a, fait) in &mut self.anneaux {
            if !*fait && ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2) + (p[2] - a[2]).powi(2)).sqrt() < 28.0 {
                *fait = true;
            }
        }
        if self.anneaux.iter().all(|a| a.1) {
            let t = self.debut.elapsed().as_secs_f32();
            self.fini = Some(t);
            if self.record.map_or(true, |r| t < r) {
                self.record = Some(t);
                enregistrer("avion_record", &self.record);
            }
        }
    }

    /// Projection écran d'un point du monde (None : derrière la caméra).
    fn projeter(&self, q: [f32; 3], centre: Pos2, f: f32) -> Option<(Pos2, f32)> {
        let d = [q[0] - self.pos[0], q[1] - self.pos[1], q[2] - self.pos[2]];
        // repère caméra : cap puis tangage puis roulis
        let (sc, cc) = self.cap.sin_cos();
        let x1 = d[0] * cc - d[2] * sc;
        let z1 = d[0] * sc + d[2] * cc;
        let (st, ct) = self.tangage.sin_cos();
        let y2 = d[1] * ct - z1 * st;
        let z2 = d[1] * st + z1 * ct;
        let (sr, cr) = self.roulis.sin_cos();
        let x3 = x1 * cr - y2 * sr;
        let y3 = x1 * sr + y2 * cr;
        if z2 < 2.0 {
            return None;
        }
        Some((Pos2::new(centre.x + x3 / z2 * f, centre.y - y3 / z2 * f), z2))
    }
}

fn couleur_sol(alt: f32, ombre: f32) -> Color32 {
    let c = if alt <= EAU + 0.5 {
        Color32::from_rgb(50, 110, 180)
    } else if alt < 15.0 {
        Color32::from_rgb(200, 190, 130)
    } else if alt < 120.0 {
        Color32::from_rgb(80, 150, 70)
    } else if alt < 220.0 {
        Color32::from_rgb(120, 110, 100)
    } else {
        Color32::from_rgb(240, 240, 245)
    };
    c.gamma_multiply(ombre.clamp(0.5, 1.0))
}

impl Outil for Avion {
    fn nom(&self) -> &'static str {
        "🛩 Simulateur d'avion"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        let cmd = ui.input(|i| {
            let t = (i.key_down(Key::ArrowDown) as i32 - i.key_down(Key::ArrowUp) as i32) as f32;
            let r = (i.key_down(Key::ArrowRight) as i32 - i.key_down(Key::ArrowLeft) as i32) as f32;
            let g = ((i.key_down(Key::Z) || i.key_down(Key::W)) as i32 - i.key_down(Key::S) as i32) as f32;
            (t, r, g)
        });
        self.avancer(dt, cmd);
        ui.ctx().request_repaint();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("⛰ {:.0} m", self.pos[1] - sol(self.pos[0], self.pos[2]).max(EAU))).size(16.0));
            ui.label(RichText::new(format!("💨 {:.0} km/h", self.vitesse * 3.6)).size(16.0));
            ui.label(RichText::new(format!("⛽ {:.0} %", self.gaz * 100.0)).size(16.0));
            ui.label(RichText::new(format!("⭕ {}/{}", self.anneaux.iter().filter(|a| a.1).count(), self.anneaux.len())).size(16.0).color(OR));
            if let Some(r) = self.record {
                ui.weak(format!("record {r:.1} s"));
            }
            if ui.button("↺ Recommencer").clicked() {
                let rec = self.record;
                *self = Avion::new();
                self.record = rec;
            }
        });
        ui.weak("Flèches ↑↓ : piquer / cabrer · ←→ : pencher pour tourner · Z / S (ou W / S) : moteur. Traverse les anneaux jaunes dans l'ordre que tu veux.");
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 6.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::hover());
        let rect = r.rect;
        let centre = rect.center();
        let f = rect.width() * 0.8;
        p.rect_filled(rect, 0.0, Color32::from_rgb(140, 190, 240));
        // horizon : ciel dégradé grossier
        let ciel_haut = Color32::from_rgb(70, 120, 200);
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.25)), 0.0, ciel_haut.lerp_to_gamma(Color32::from_rgb(140, 190, 240), 0.4));
        // terrain : grille autour de l'avion, du plus loin au plus près
        let pasg = 60.0;
        let n = 34i32;
        let (cx, cz) = ((self.pos[0] / pasg).floor() as i32, (self.pos[2] / pasg).floor() as i32);
        let mut quads: Vec<(f32, [Pos2; 4], Color32)> = vec![];
        let p_clip = p.with_clip_rect(rect);
        for gz in -n..=n {
            for gx in -n..=n {
                let (x0, z0) = ((cx + gx) as f32 * pasg, (cz + gz) as f32 * pasg);
                let coins = [(x0, z0), (x0 + pasg, z0), (x0 + pasg, z0 + pasg), (x0, z0 + pasg)];
                let mut pts = [Pos2::ZERO; 4];
                let mut prof = 0.0;
                let mut ok = true;
                let mut alt_moy = 0.0;
                for (k, (x, z)) in coins.iter().enumerate() {
                    let a = sol(*x, *z);
                    alt_moy += a / 4.0;
                    match self.projeter([*x, a.max(EAU), *z], centre, f) {
                        Some((q, d)) => {
                            pts[k] = q;
                            prof += d / 4.0;
                        }
                        None => ok = false,
                    }
                }
                if !ok || prof > 2000.0 {
                    continue;
                }
                // ombrage selon la pente
                let pente = sol(x0 + pasg, z0) - sol(x0, z0);
                let brume = (prof / 2000.0).powf(1.5);
                let c = couleur_sol(alt_moy, 0.85 + pente * 0.01).lerp_to_gamma(Color32::from_rgb(170, 200, 230), brume);
                quads.push((prof, pts, c));
            }
        }
        quads.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, pts, c) in quads {
            p_clip.add(Shape::convex_polygon(pts.to_vec(), c, Stroke::NONE));
        }
        // anneaux
        let mut ann: Vec<(f32, Pos2, f32, bool)> = self.anneaux.iter().filter_map(|(a, fait)| self.projeter(*a, centre, f).map(|(q, d)| (d, q, 25.0 / d * f, *fait))).collect();
        ann.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, q, rayon, fait) in ann {
            if rayon > 2.0 {
                p_clip.circle_stroke(q, rayon, Stroke::new((rayon * 0.15).clamp(1.5, 12.0), if fait { Color32::from_rgba_unmultiplied(120, 255, 120, 90) } else { OR }));
            }
        }
        // viseur et horizon artificiel
        p.line_segment([centre - Vec2::new(30.0, 0.0), centre - Vec2::new(10.0, 0.0)], Stroke::new(2.0f32, Color32::WHITE));
        p.line_segment([centre + Vec2::new(10.0, 0.0), centre + Vec2::new(30.0, 0.0)], Stroke::new(2.0f32, Color32::WHITE));
        p.circle_filled(centre, 2.5, Color32::WHITE);
        // boussole
        let b = rect.right_top() + Vec2::new(-50.0, 50.0);
        p.circle_filled(b, 34.0, Color32::from_black_alpha(120));
        let nord = -self.cap;
        p.text(b + Vec2::new(nord.sin(), -nord.cos()) * 24.0, Align2::CENTER_CENTER, "N", FontId::proportional(14.0), ROSE);
        p.line_segment([b, b + Vec2::new(0.0, -20.0)], Stroke::new(2.0f32, Color32::WHITE));
        // flèche vers le prochain anneau
        if let Some((a, _)) = self.anneaux.iter().filter(|a| !a.1).min_by(|x, y| {
            let d = |q: &[f32; 3]| (q[0] - self.pos[0]).powi(2) + (q[2] - self.pos[2]).powi(2);
            d(&x.0).total_cmp(&d(&y.0))
        }) {
            let ang = (a[0] - self.pos[0]).atan2(a[2] - self.pos[2]) - self.cap;
            p.line_segment([b, b + Vec2::new(ang.sin(), -ang.cos()) * 30.0], Stroke::new(3.0f32, OR));
        }
        if self.crash {
            p.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(120, 0, 0, 120));
            p.text(centre, Align2::CENTER_CENTER, "💥 Crash ! « Recommencer » pour redécoller", FontId::proportional(28.0), Color32::WHITE);
        } else if let Some(t) = self.fini {
            p.text(centre - Vec2::new(0.0, 60.0), Align2::CENTER_CENTER, format!("🏆 Tous les anneaux en {t:.1} s !"), FontId::proportional(30.0), Color32::WHITE);
        }
    }
}

// ===================================================================================================
// 🏎 Course vue de dessus
// ===================================================================================================

/// Circuits : points de passage (repère 0..1000 × 0..600), reliés en boucle.
pub fn circuit(k: usize) -> Vec<Pos2> {
    let pts: &[(f32, f32)] = match k {
        0 => &[(150.0, 300.0), (200.0, 120.0), (500.0, 80.0), (820.0, 130.0), (880.0, 300.0), (820.0, 480.0), (500.0, 520.0), (200.0, 480.0)],
        1 => &[(120.0, 120.0), (880.0, 100.0), (900.0, 300.0), (600.0, 320.0), (560.0, 500.0), (880.0, 520.0), (850.0, 560.0), (120.0, 540.0), (100.0, 330.0), (350.0, 300.0), (330.0, 160.0)],
        _ => &[(500.0, 80.0), (900.0, 150.0), (650.0, 300.0), (900.0, 460.0), (500.0, 530.0), (100.0, 460.0), (350.0, 300.0), (100.0, 150.0)],
    };
    // lissage (Catmull-Rom)
    let n = pts.len();
    let mut v = vec![];
    for i in 0..n {
        let p = |k: usize| Vec2::new(pts[k % n].0, pts[k % n].1);
        let (p0, p1, p2, p3) = (p(i + n - 1), p(i), p(i + 1), p(i + 2));
        for s in 0..12 {
            let t = s as f32 / 12.0;
            let q = 0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t);
            v.push(q.to_pos2());
        }
    }
    v
}

pub const LARGEUR_PISTE: f32 = 70.0;

/// Distance au tracé et index du point le plus proche.
pub fn sur_piste(c: &[Pos2], p: Pos2) -> (f32, usize) {
    let mut best = (f32::MAX, 0);
    for i in 0..c.len() {
        let (a, b) = (c[i], c[(i + 1) % c.len()]);
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
        let d = (a + ab * t - p).length();
        if d < best.0 {
            best = (d, i);
        }
    }
    best
}

#[derive(Clone, Debug)]
pub struct Voiture {
    pub p: Pos2,
    pub ang: f32,
    pub v: f32,
    pub prog: usize,
    pub tours: u32,
    pub couleur: Color32,
}

impl Voiture {
    /// (accélérer, freiner, gauche, droite)
    pub fn conduire(&mut self, dt: f32, cmd: (bool, bool, bool, bool), piste: &[Pos2]) {
        let (d, idx) = sur_piste(piste, self.p);
        let herbe = d > LARGEUR_PISTE / 2.0;
        let max = if herbe { 90.0 } else { 260.0 };
        if cmd.0 {
            self.v += 220.0 * dt;
        }
        if cmd.1 {
            self.v -= 300.0 * dt;
        }
        self.v -= self.v * dt * if herbe { 2.2 } else { 0.6 };
        self.v = self.v.clamp(-60.0, max);
        let virage = 2.8 * (self.v / 200.0).clamp(-1.0, 1.0);
        if cmd.2 {
            self.ang -= virage * dt;
        }
        if cmd.3 {
            self.ang += virage * dt;
        }
        self.p += Vec2::angled(self.ang) * self.v * dt;
        self.p.x = self.p.x.clamp(0.0, 1000.0);
        self.p.y = self.p.y.clamp(0.0, 600.0);
        // progression : on avance d'un point à la fois (pas de raccourci)
        let n = piste.len();
        let suivant = (self.prog + 1) % n;
        if idx == suivant || (idx > self.prog && idx < self.prog + 6 && idx < n) {
            if idx < self.prog && self.prog > n - 8 {
                self.tours += 1;
            }
            self.prog = idx;
        } else if self.prog > n - 6 && idx < 5 {
            self.tours += 1;
            self.prog = idx;
        }
    }
}

pub struct Course {
    piste_n: usize,
    piste: Vec<Pos2>,
    voitures: Vec<Voiture>,
    ordi: bool,
    tours: u32,
    depart: Option<Instant>,
    gagnant: Option<usize>,
    dernier: Instant,
    traces: Vec<Pos2>,
}

impl Course {
    pub fn new() -> Self {
        let mut c = Course { piste_n: 0, piste: circuit(0), voitures: vec![], ordi: false, tours: 3, depart: None, gagnant: None, dernier: Instant::now(), traces: vec![] };
        c.placer();
        c
    }

    fn placer(&mut self) {
        self.piste = circuit(self.piste_n);
        let (a, b) = (self.piste[0], self.piste[1]);
        let ang = (b - a).angle();
        let cote = Vec2::angled(ang + PI / 2.0) * 14.0;
        self.voitures = vec![Voiture { p: a + cote, ang, v: 0.0, prog: 0, tours: 0, couleur: ROSE }, Voiture { p: a - cote, ang, v: 0.0, prog: 0, tours: 0, couleur: OR }];
        self.depart = None;
        self.gagnant = None;
        self.traces.clear();
    }

    fn pilote_ordi(&self) -> (bool, bool, bool, bool) {
        let v = &self.voitures[1];
        let cible = self.piste[(v.prog + 4) % self.piste.len()];
        let voulu = (cible - v.p).angle();
        let mut d = voulu - v.ang;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        (d.abs() < 1.0 || v.v < 80.0, d.abs() > 1.2 && v.v > 150.0, d < -0.05, d > 0.05)
    }
}

impl Outil for Course {
    fn nom(&self) -> &'static str {
        "🏎 Course à deux"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["Ovale", "Épingle", "Étoile"].iter().enumerate() {
                if ui.selectable_label(self.piste_n == k, *n).clicked() {
                    self.piste_n = k;
                    self.placer();
                }
            }
            ui.separator();
            ui.selectable_value(&mut self.ordi, false, "👥 À deux");
            ui.selectable_value(&mut self.ordi, true, "🤖 Contre l'ordi");
            crate::outil::curseur(ui, egui::Slider::new(&mut self.tours, 1..=10).text("tours"));
            if ui.button(RichText::new("🏁 Départ").size(16.0)).clicked() {
                self.placer();
                self.depart = Some(Instant::now());
            }
        });
        ui.weak(if self.ordi { "Rose : Z/W accélérer, S freiner, Q/A et D tourner (ou les flèches)." } else { "Rose : Z/W, S, Q/A, D · Jaune : les flèches. L'herbe ralentit !" });
        let lance = self.depart.is_some_and(|d| d.elapsed() > Duration::from_secs(3)) && self.gagnant.is_none();
        if self.depart.is_some() {
            ui.ctx().request_repaint();
        }
        if lance {
            let (c1, c2) = ui.input(|i| {
                let z = i.key_down(Key::Z) || i.key_down(Key::W);
                let s = i.key_down(Key::S);
                let q = i.key_down(Key::Q) || i.key_down(Key::A);
                let d = i.key_down(Key::D);
                let fl = (i.key_down(Key::ArrowUp), i.key_down(Key::ArrowDown), i.key_down(Key::ArrowLeft), i.key_down(Key::ArrowRight));
                (if self.ordi { (z || fl.0, s || fl.1, q || fl.2, d || fl.3) } else { (z, s, q, d) }, fl)
            });
            let c2 = if self.ordi { self.pilote_ordi() } else { c2 };
            let piste = self.piste.clone();
            self.voitures[0].conduire(dt, c1, &piste);
            self.voitures[1].conduire(dt, c2, &piste);
            // chocs entre voitures
            let d = self.voitures[1].p - self.voitures[0].p;
            if d.length() < 16.0 && d.length() > 0.01 {
                let n = d.normalized() * (16.0 - d.length()) / 2.0;
                self.voitures[0].p -= n;
                self.voitures[1].p += n;
                self.voitures[0].v *= 0.9;
                self.voitures[1].v *= 0.9;
            }
            for (k, v) in self.voitures.iter().enumerate() {
                if v.tours >= self.tours && self.gagnant.is_none() {
                    self.gagnant = Some(k);
                }
            }
        }
        ui.horizontal(|ui| {
            for (k, v) in self.voitures.iter().enumerate() {
                ui.label(RichText::new(format!("{} tour {}/{}", if k == 0 { "🟪" } else { "🟨" }, (v.tours + 1).min(self.tours), self.tours)).color(v.couleur).size(16.0).strong());
            }
            if let Some(d) = self.depart {
                ui.label(format!("⏱ {:.1} s", (d.elapsed().as_secs_f32() - 3.0).max(0.0)));
            }
        });
        let taille = Vec2::new(ui.available_width(), ui.available_height().max(240.0));
        let e = (taille.x / 1000.0).min(taille.y / 600.0);
        let (r, p) = ui.allocate_painter(Vec2::new(1000.0 * e, 600.0 * e), Sense::hover());
        let o = r.rect.min;
        let a_ecran = |q: Pos2| o + q.to_vec2() * e;
        p.rect_filled(r.rect, 6.0, Color32::from_rgb(70, 140, 60));
        let pts: Vec<Pos2> = self.piste.iter().map(|q| a_ecran(*q)).collect();
        let mut boucle = pts.clone();
        boucle.push(pts[0]);
        p.add(Shape::line(boucle.clone(), Stroke::new(LARGEUR_PISTE * e + 6.0, Color32::from_rgb(220, 220, 220))));
        p.add(Shape::line(boucle.clone(), Stroke::new(LARGEUR_PISTE * e, Color32::from_gray(70))));
        p.add(Shape::dashed_line(&boucle, Stroke::new(1.5f32, Color32::from_gray(150)), 10.0, 14.0));
        // ligne de départ
        let (a, b) = (self.piste[0], self.piste[1]);
        let n = Vec2::angled((b - a).angle() + PI / 2.0) * LARGEUR_PISTE / 2.0;
        p.line_segment([a_ecran(a + n), a_ecran(a - n)], Stroke::new(6.0 * e, Color32::WHITE));
        for v in &self.voitures {
            let c = a_ecran(v.p);
            let av = Vec2::angled(v.ang) * 11.0 * e;
            let co = Vec2::angled(v.ang + PI / 2.0) * 6.0 * e;
            p.add(Shape::convex_polygon(vec![c + av + co, c + av - co, c - av - co, c - av + co], v.couleur, Stroke::new(1.0f32, Color32::BLACK)));
            p.circle_filled(c + av * 0.4, 3.0 * e, Color32::from_rgb(40, 60, 90));
        }
        if let Some(d) = self.depart {
            let t = d.elapsed().as_secs_f32();
            if t < 3.0 {
                p.text(r.rect.center(), Align2::CENTER_CENTER, format!("{}", 3 - t as u32), FontId::proportional(80.0), Color32::WHITE);
            } else if t < 3.8 {
                p.text(r.rect.center(), Align2::CENTER_CENTER, "GO !", FontId::proportional(80.0), VERT);
            }
        }
        if let Some(g) = self.gagnant {
            let txt = if self.ordi && g == 1 { "🤖 L'ordi gagne !".to_string() } else if g == 0 { "🟪 Rose gagne !".into() } else { "🟨 Jaune gagne !".into() };
            p.text(r.rect.center(), Align2::CENTER_CENTER, txt, FontId::proportional(48.0), Color32::WHITE);
        }
    }
}

// ===================================================================================================
// 🎣 Pêche
// ===================================================================================================

/// Espèces : (nom, profondeur min/max 0..1, poids min/max en kg, rareté 1 = commun)
pub const POISSONS: &[(&str, f32, f32, f32, f32, u32)] = &[
    ("Gardon", 0.0, 0.5, 0.1, 0.6, 1),
    ("Perche", 0.2, 0.7, 0.2, 1.5, 1),
    ("Truite", 0.0, 0.6, 0.4, 3.0, 2),
    ("Brochet", 0.3, 0.9, 1.5, 9.0, 3),
    ("Carpe", 0.5, 1.0, 2.0, 15.0, 2),
    ("Silure", 0.8, 1.0, 5.0, 40.0, 5),
    ("Sandre", 0.5, 1.0, 1.0, 6.0, 3),
    ("Tanche", 0.6, 1.0, 0.5, 3.0, 2),
    ("Vieille botte", 0.7, 1.0, 0.8, 0.8, 4),
    ("Écrevisse", 0.85, 1.0, 0.05, 0.15, 3),
];

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Carnet {
    /// nom → (nombre, record en kg)
    prises: Vec<(String, u32, f32)>,
}

#[derive(PartialEq)]
enum EtatPeche {
    Pret,
    Charge(Instant),
    Attente { fin: f32, touche: Option<Instant> },
    Combat { poisson: usize, poids: f32, distance: f32, tension: f32, fuite: f32 },
    Prise(usize, f32),
    Rate(String),
}

pub struct Peche {
    e: EtatPeche,
    carnet: Carnet,
    flotteur: f32, // distance de lancer 0..1
    dernier: Instant,
    temps: f32,
}

impl Peche {
    pub fn new() -> Self {
        Peche { e: EtatPeche::Pret, carnet: charger("peche_carnet"), flotteur: 0.5, dernier: Instant::now(), temps: 0.0 }
    }

    /// Poisson qui mord, selon la profondeur (plus loin = plus profond).
    pub fn tirer_poisson(prof: f32, r: &mut impl FnMut() -> f32) -> (usize, f32) {
        let c: Vec<usize> = (0..POISSONS.len()).filter(|k| prof >= POISSONS[*k].1 - 0.05 && prof <= POISSONS[*k].2 + 0.05).collect();
        let poids_total: f32 = c.iter().map(|k| 1.0 / POISSONS[*k].5 as f32).sum();
        let mut x = r() * poids_total;
        let mut choisi = c[0];
        for k in &c {
            x -= 1.0 / POISSONS[*k].5 as f32;
            if x <= 0.0 {
                choisi = *k;
                break;
            }
        }
        let (_, _, _, a, b, _) = POISSONS[choisi];
        (choisi, a + (b - a) * r().powf(2.0))
    }

    fn noter(&mut self, k: usize, poids: f32) {
        let nom = POISSONS[k].0.to_string();
        match self.carnet.prises.iter_mut().find(|p| p.0 == nom) {
            Some(p) => {
                p.1 += 1;
                p.2 = p.2.max(poids);
            }
            None => self.carnet.prises.push((nom, 1, poids)),
        }
        enregistrer("peche_carnet", &self.carnet);
    }
}

impl Outil for Peche {
    fn nom(&self) -> &'static str {
        "🎣 Pêche"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        self.temps += dt;
        ui.ctx().request_repaint_after(Duration::from_millis(30));
        let tirer = ui.input(|i| i.key_down(Key::Space) || i.pointer.primary_down());
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("📖 {} espèces sur {}", self.carnet.prises.len(), POISSONS.len())).size(16.0));
            let total: u32 = self.carnet.prises.iter().map(|p| p.1).sum();
            ui.label(format!("· {total} prises"));
        });
        let consigne = match &self.e {
            EtatPeche::Pret => "Appuie (souris ou Espace) et relâche pour lancer : plus tu tiens, plus c'est loin (et profond).",
            EtatPeche::Charge(_) => "Relâche pour lancer !",
            EtatPeche::Attente { touche: None, .. } => "Patience… le flotteur bouge à peine.",
            EtatPeche::Attente { touche: Some(_), .. } => "Ça mord ! Clique vite !",
            EtatPeche::Combat { .. } => "Maintiens pour remonter, relâche quand la ligne est trop tendue (rouge).",
            EtatPeche::Prise(..) | EtatPeche::Rate(_) => "Clique pour relancer.",
        };
        ui.weak(consigne);
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 140.0).max(260.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click());
        let rect = r.rect;
        let surface = rect.top() + rect.height() * 0.38;
        // ciel, montagnes, eau, fond
        p.rect_filled(rect, 0.0, Color32::from_rgb(250, 200, 160).lerp_to_gamma(Color32::from_rgb(150, 190, 240), 0.5 + 0.5 * (self.temps * 0.02).sin()));
        let mut mont = vec![Pos2::new(rect.left(), surface)];
        for k in 0..=12 {
            let x = rect.left() + rect.width() * k as f32 / 12.0;
            mont.push(Pos2::new(x, surface - 30.0 - 40.0 * ((k as f32 * 1.7).sin().abs())));
        }
        mont.push(Pos2::new(rect.right(), surface));
        p.add(Shape::convex_polygon(vec![Pos2::new(rect.left(), surface), Pos2::new(rect.right(), surface), Pos2::new(rect.right(), surface - 20.0), Pos2::new(rect.left(), surface - 20.0)], Color32::from_rgb(90, 130, 90), Stroke::NONE));
        p.add(Shape::line(mont, Stroke::new(3.0f32, Color32::from_rgb(80, 110, 90))));
        let eau = Rect::from_min_max(Pos2::new(rect.left(), surface), rect.max);
        p.rect_filled(eau, 0.0, Color32::from_rgb(40, 100, 150));
        // fond de plus en plus profond vers la droite
        let fond: Vec<Pos2> = (0..=20).map(|k| {
            let x = k as f32 / 20.0;
            Pos2::new(rect.left() + rect.width() * x, surface + (rect.bottom() - surface) * (0.25 + 0.7 * x))
        }).collect();
        let mut poly = fond.clone();
        poly.push(rect.right_bottom());
        poly.push(rect.left_bottom());
        p.add(Shape::Path(egui::epaint::PathShape { points: poly, closed: true, fill: Color32::from_rgb(90, 75, 50), stroke: Stroke::NONE.into() }));
        // reflets
        for k in 0..8 {
            let x = rect.left() + ((k as f32 * 137.0 + self.temps * 12.0) % rect.width());
            p.line_segment([Pos2::new(x, surface + 6.0 + k as f32 * 3.0), Pos2::new(x + 20.0, surface + 6.0 + k as f32 * 3.0)], Stroke::new(1.0f32, Color32::from_white_alpha(40)));
        }
        // pêcheur sur la rive gauche
        let canne = Pos2::new(rect.left() + 40.0, surface - 40.0);
        p.circle_filled(Pos2::new(rect.left() + 30.0, surface - 50.0), 9.0, Color32::from_rgb(240, 200, 160));
        p.rect_filled(Rect::from_min_size(Pos2::new(rect.left() + 22.0, surface - 42.0), Vec2::new(16.0, 30.0)), 3.0, Color32::from_rgb(60, 90, 160));
        let bout = canne + Vec2::new(70.0, -60.0);
        p.line_segment([canne, bout], Stroke::new(3.0f32, Color32::from_rgb(110, 70, 40)));
        let fx = rect.left() + 120.0 + (rect.width() - 160.0) * self.flotteur;
        let mut fy = surface;
        let clic = r.clicked();
        // automate
        let prof = self.flotteur;
        let mut suivant: Option<EtatPeche> = None;
        match &mut self.e {
            EtatPeche::Pret => {
                if r.is_pointer_button_down_on() || ui.input(|i| i.key_pressed(Key::Space)) {
                    suivant = Some(EtatPeche::Charge(Instant::now()));
                }
            }
            EtatPeche::Charge(t) => {
                let f = ((t.elapsed().as_secs_f32() * 0.7) % 2.0 - 1.0).abs();
                self.flotteur = 1.0 - f;
                if !tirer {
                    suivant = Some(EtatPeche::Attente { fin: 2.0 + alea() * 8.0, touche: None });
                }
            }
            EtatPeche::Attente { fin, touche } => {
                *fin -= dt;
                fy += (self.temps * 2.0).sin() * 1.5;
                match touche {
                    None if *fin <= 0.0 => *touche = Some(Instant::now()),
                    None => {
                        if clic {
                            suivant = Some(EtatPeche::Rate("Trop tôt : le poisson n'avait pas mordu.".into()));
                        }
                    }
                    Some(t) => {
                        fy += 10.0 + (self.temps * 30.0).sin() * 4.0;
                        if clic {
                            let (k, poids) = Peche::tirer_poisson(prof, &mut alea);
                            suivant = Some(EtatPeche::Combat { poisson: k, poids, distance: 1.0, tension: 0.3, fuite: 0.0 });
                        } else if t.elapsed() > Duration::from_millis(1100) {
                            suivant = Some(EtatPeche::Rate("Trop tard : le poisson a filé.".into()));
                        }
                    }
                }
            }
            EtatPeche::Combat { poisson, poids, distance, tension, fuite } => {
                let force = (0.4 + poids.sqrt() * 0.25).min(1.6);
                *fuite += dt;
                let tire = (*fuite * 1.7 + *poids).sin() * 0.5 + 0.5; // le poisson tire par à-coups
                if tirer {
                    *tension += dt * (0.35 + force * tire * 0.6);
                    *distance -= dt * 0.12 / force.max(0.5);
                } else {
                    *tension -= dt * 0.5;
                    *distance += dt * 0.03 * tire * force;
                }
                *tension = tension.clamp(0.0, 1.2);
                *distance = distance.clamp(0.0, 1.0);
                self.flotteur = *distance * prof;
                if *tension >= 1.0 {
                    suivant = Some(EtatPeche::Rate(format!("Crac ! La ligne a cassé ({} de {:.1} kg).", POISSONS[*poisson].0, poids)));
                } else if *distance <= 0.0 {
                    suivant = Some(EtatPeche::Prise(*poisson, *poids));
                } else if *tension <= 0.0 && *fuite > 3.0 && tire > 0.95 {
                    suivant = Some(EtatPeche::Rate("La ligne était trop molle : le poisson s'est décroché.".into()));
                }
                fy += 8.0;
                // jauge de tension
                let j = Rect::from_min_size(rect.left_top() + Vec2::new(20.0, 20.0), Vec2::new(200.0, 16.0));
                p.rect_filled(j, 4.0, Color32::from_black_alpha(120));
                p.rect_filled(Rect::from_min_size(j.min, Vec2::new(200.0 * tension.min(1.0), 16.0)), 4.0, if *tension > 0.8 { Color32::RED } else if *tension > 0.15 { VERT } else { OR });
                p.text(j.right_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, "tension", FontId::proportional(13.0), Color32::WHITE);
                // le poisson sous l'eau
                let px = rect.left() + 120.0 + (rect.width() - 160.0) * self.flotteur;
                let py = surface + 40.0 + 60.0 * prof;
                let t = 10.0 + poids.sqrt() * 6.0;
                p.add(Shape::convex_polygon(vec![Pos2::new(px - t, py), Pos2::new(px, py - t * 0.45), Pos2::new(px + t, py), Pos2::new(px, py + t * 0.45)], Color32::from_rgb(170, 170, 120), Stroke::NONE));
                p.line_segment([Pos2::new(px, py), Pos2::new(px, surface)], Stroke::new(1.0f32, Color32::from_white_alpha(120)));
            }
            EtatPeche::Prise(k, poids) => {
                p.text(rect.center(), Align2::CENTER_CENTER, format!("🐟 {} de {:.2} kg !", POISSONS[*k].0, poids), FontId::proportional(30.0), Color32::WHITE);
                if clic {
                    suivant = Some(EtatPeche::Pret);
                }
            }
            EtatPeche::Rate(t) => {
                p.text(rect.center(), Align2::CENTER_CENTER, t.as_str(), FontId::proportional(22.0), Color32::WHITE);
                if clic {
                    suivant = Some(EtatPeche::Pret);
                }
            }
        }
        if let Some(EtatPeche::Prise(k, poids)) = &suivant {
            self.noter(*k, *poids);
        }
        if let Some(s) = suivant {
            self.e = s;
        }
        let lance = !matches!(self.e, EtatPeche::Pret | EtatPeche::Charge(_));
        let fx2 = rect.left() + 120.0 + (rect.width() - 160.0) * self.flotteur;
        if lance || matches!(self.e, EtatPeche::Charge(_)) {
            let fxa = if lance { fx2 } else { fx };
            p.line_segment([bout, Pos2::new(fxa, fy)], Stroke::new(1.0f32, Color32::from_white_alpha(160)));
            p.circle_filled(Pos2::new(fxa, fy), 5.0, Color32::RED);
            p.circle_filled(Pos2::new(fxa, fy - 4.0), 3.0, Color32::WHITE);
        }
        // carnet
        ui.horizontal_wrapped(|ui| {
            for (nom, _, _, _, _, rare) in POISSONS {
                match self.carnet.prises.iter().find(|p| p.0 == *nom) {
                    Some((_, n, rec)) => {
                        ui.label(RichText::new(format!("{nom} ×{n} ({rec:.1} kg)")).color(if *rare >= 4 { OR } else { Color32::LIGHT_GRAY }));
                    }
                    None => {
                        ui.weak("❓ ???");
                    }
                }
            }
        });
    }
}

// ===================================================================================================
// ⚽ Tirs au but
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Tir,
    Vol { t: f32, cible: Pos2, plongeon: f32, puissance: f32 },
    Garde { t: f32, cible: Pos2, plongeon: Option<f32> },
    Resultat { but: bool, t: f32, joueur: bool },
}

pub struct TirsAuBut {
    phase: Phase,
    /// buts : (joueur, ordi) et tirs tentés
    score: [u32; 2],
    tirs: [u32; 2],
    historique: Vec<(bool, bool)>, // (tir du joueur ?, but ?)
    charge: Option<Instant>,
    dernier: Instant,
    gauches: u32, // pour que l'ordi apprenne tes habitudes
    droites: u32,
    victoires: u32,
}

/// Le but est le rectangle (-1..1) × (0..1) ; le gardien couvre ±0.28 autour de sa position.
pub fn arret(cible: Pos2, plongeon: f32, puissance: f32) -> bool {
    let portee = 0.32 - puissance * 0.1;
    (cible.x - plongeon).abs() < portee && cible.y < 0.95
}

impl TirsAuBut {
    pub fn new() -> Self {
        TirsAuBut { phase: Phase::Tir, score: [0; 2], tirs: [0; 2], historique: vec![], charge: None, dernier: Instant::now(), gauches: 1, droites: 1, victoires: charger::<Option<u32>>("tirs_au_but").unwrap_or(0) }
    }

    fn fini(&self) -> Option<bool> {
        let [a, b] = self.score;
        let [ta, tb] = self.tirs;
        let reste_a = 5u32.saturating_sub(ta);
        let reste_b = 5u32.saturating_sub(tb);
        if ta <= 5 && tb <= 5 && (ta < 5 || tb < 5) {
            if a > b + reste_b {
                return Some(true);
            }
            if b > a + reste_a {
                return Some(false);
            }
            return None;
        }
        // mort subite : après autant de tirs chacun
        (ta == tb && a != b).then_some(a > b)
    }
}

impl Outil for TirsAuBut {
    fn nom(&self) -> &'static str {
        "⚽ Tirs au but"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        let fin = self.fini();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Toi {} — {} Ordi", self.score[0], self.score[1])).size(24.0).strong());
            for (joueur, but) in &self.historique {
                ui.label(RichText::new(if *but { "●" } else { "○" }).color(if *joueur { ROSE } else { OR }).size(18.0));
            }
            ui.weak(format!("🏆 {} séance(s) gagnée(s)", self.victoires));
            if ui.button("🔄 Nouvelle séance").clicked() {
                let v = self.victoires;
                *self = TirsAuBut::new();
                self.victoires = v;
            }
        });
        ui.weak(match self.phase {
            Phase::Tir | Phase::Vol { .. } => "Tu tires : maintiens le clic pour la puissance et relâche sur l'endroit du but visé. Trop fort = risque de passer au-dessus !",
            _ => "Tu gardes : clique à gauche ou à droite du gardien pour plonger, au bon moment.",
        });
        let taille = Vec2::new(ui.available_width(), ui.available_height().max(280.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click_and_drag());
        let rect = r.rect;
        // terrain en perspective
        p.rect_filled(rect, 0.0, Color32::from_rgb(40, 120, 50));
        for k in 0..8 {
            let y = rect.top() + rect.height() * (0.2 + k as f32 * 0.1);
            p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), rect.height() * 0.05)), 0.0, Color32::from_rgb(50, 135, 60));
        }
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.2)), 0.0, Color32::from_rgb(30, 30, 60));
        for k in 0..60 {
            let x = rect.left() + (k as f32 * 37.0) % rect.width();
            p.circle_filled(Pos2::new(x, rect.top() + 10.0 + (k % 5) as f32 * 12.0), 4.0, [ROSE, OR, Color32::WHITE, Color32::LIGHT_BLUE][k % 4].gamma_multiply(0.6));
        }
        let lb = rect.width() * 0.62;
        let hb = lb * 0.33;
        let base = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.62);
        let but_ecran = |q: Pos2| Pos2::new(base.x + q.x * lb / 2.0, base.y - q.y * hb);
        let vers_but = |m: Pos2| Pos2::new((m.x - base.x) / (lb / 2.0), (base.y - m.y) / hb);
        // filet
        let cadre = Rect::from_min_max(but_ecran(Pos2::new(-1.0, 1.0)), but_ecran(Pos2::new(1.0, 0.0)));
        p.rect_filled(cadre, 0.0, Color32::from_white_alpha(25));
        for k in 0..20 {
            let x = cadre.left() + cadre.width() * k as f32 / 20.0;
            p.line_segment([Pos2::new(x, cadre.top()), Pos2::new(x, cadre.bottom())], Stroke::new(0.5f32, Color32::from_white_alpha(60)));
        }
        for k in 0..7 {
            let y = cadre.top() + cadre.height() * k as f32 / 7.0;
            p.line_segment([Pos2::new(cadre.left(), y), Pos2::new(cadre.right(), y)], Stroke::new(0.5f32, Color32::from_white_alpha(60)));
        }
        p.line_segment([cadre.left_bottom(), cadre.left_top()], Stroke::new(6.0f32, Color32::WHITE));
        p.line_segment([cadre.left_top(), cadre.right_top()], Stroke::new(6.0f32, Color32::WHITE));
        p.line_segment([cadre.right_top(), cadre.right_bottom()], Stroke::new(6.0f32, Color32::WHITE));
        p.line_segment([Pos2::new(rect.left(), base.y), Pos2::new(rect.right(), base.y)], Stroke::new(2.0f32, Color32::from_white_alpha(180)));
        let point = Pos2::new(base.x, rect.bottom() - rect.height() * 0.1);
        let gardien = |p: &egui::Painter, x: f32, couleur: Color32, inclin: f32| {
            let c = but_ecran(Pos2::new(x, 0.35));
            let corps = Vec2::angled(-PI / 2.0 + inclin);
            p.line_segment([c - corps * hb * 0.3, c + corps * hb * 0.35], Stroke::new(hb * 0.18, couleur));
            p.circle_filled(c + corps * hb * 0.48, hb * 0.1, Color32::from_rgb(240, 200, 160));
            let bras = Vec2::angled(inclin);
            p.line_segment([c + corps * hb * 0.25 - bras * hb * 0.35, c + corps * hb * 0.25 + bras * hb * 0.35], Stroke::new(hb * 0.07, couleur));
        };
        let mut nouvelle = None;
        match self.phase {
            Phase::Tir => {
                gardien(&p, 0.0, OR, 0.0);
                p.circle_filled(point, 12.0, Color32::WHITE);
                if fin.is_none() {
                    if r.drag_started() || r.is_pointer_button_down_on() && self.charge.is_none() {
                        self.charge = Some(Instant::now());
                    }
                    if let Some(c) = self.charge {
                        let f = (c.elapsed().as_secs_f32() * 0.9).min(1.0);
                        let j = Rect::from_min_size(point + Vec2::new(30.0, -10.0), Vec2::new(120.0, 14.0));
                        p.rect_filled(j, 4.0, Color32::from_black_alpha(140));
                        p.rect_filled(Rect::from_min_size(j.min, Vec2::new(120.0 * f, 14.0)), 4.0, if f > 0.85 { Color32::RED } else { VERT });
                        if let Some(m) = r.hover_pos().or(r.interact_pointer_pos()) {
                            p.circle_stroke(m, 10.0, Stroke::new(2.0f32, ROSE));
                        }
                        if !ui.input(|i| i.pointer.primary_down()) {
                            self.charge = None;
                            let m = r.interact_pointer_pos().or(r.hover_pos()).unwrap_or(base);
                            let mut cible = vers_but(m);
                            // imprécision : plus c'est fort, plus ça dévie
                            cible.x += (alea() - 0.5) * 0.25 * f;
                            cible.y += (alea() - 0.3) * 0.5 * f * f;
                            if cible.x < 0.0 {
                                self.gauches += 1;
                            } else {
                                self.droites += 1;
                            }
                            // l'ordi plonge plutôt du côté où tu tires souvent
                            let cote = if alea() * ((self.gauches + self.droites) as f32) < (self.gauches as f32) { -1.0 } else { 1.0 };
                            let plongeon = if alea() < 0.2 { 0.0 } else { cote * (0.35 + alea() * 0.5) };
                            nouvelle = Some(Phase::Vol { t: 0.0, cible, plongeon, puissance: f });
                        }
                    }
                }
            }
            Phase::Vol { t, cible, plongeon, puissance } => {
                let t = t + dt * (1.4 + puissance);
                let gx = plongeon * (t * 1.6).min(1.0);
                gardien(&p, gx, OR, gx * 0.9);
                let fin_b = but_ecran(cible);
                let b = point + (fin_b - point) * t.min(1.0) - Vec2::new(0.0, (t.min(1.0) * PI).sin() * 30.0);
                p.circle_filled(b, 12.0 * (1.0 - t.min(1.0) * 0.5), Color32::WHITE);
                if t >= 1.0 {
                    let dedans = cible.x.abs() < 1.0 && cible.y < 1.0 && cible.y > 0.0;
                    let but = dedans && !arret(cible, plongeon, puissance);
                    nouvelle = Some(Phase::Resultat { but, t: 0.0, joueur: true });
                } else {
                    nouvelle = Some(Phase::Vol { t, cible, plongeon, puissance });
                }
            }
            Phase::Garde { t, cible, plongeon } => {
                let t = t + dt;
                let elan = 1.2; // l'ordi prend son élan
                let mut plonge = plongeon;
                if plonge.is_none() && r.clicked() {
                    if let Some(m) = r.interact_pointer_pos() {
                        plonge = Some(vers_but(m).x.clamp(-0.9, 0.9));
                    }
                }
                let gx = plonge.map(|x| x * ((t - elan).max(0.0) * 3.0 + 0.3).min(1.0)).unwrap_or(0.0);
                gardien(&p, gx, ROSE, gx * 0.9);
                let tt = ((t - elan) * 1.8).clamp(0.0, 1.0);
                let b = point + (but_ecran(cible) - point) * tt - Vec2::new(0.0, (tt * PI).sin() * 30.0);
                p.circle_filled(b, 12.0 * (1.0 - tt * 0.5), Color32::WHITE);
                if t < elan {
                    p.text(point - Vec2::new(0.0, 40.0), Align2::CENTER_CENTER, "L'ordi prend son élan…", FontId::proportional(18.0), Color32::WHITE);
                }
                if tt >= 1.0 {
                    let pl = plonge.unwrap_or(0.0);
                    // plonger trop tôt (avant le tir) est vu par l'ordi
                    let but = !(cible.x.abs() < 1.0 && cible.y < 1.0) || !arret(cible, pl, 0.4);
                    let but = but && cible.x.abs() < 1.0 && cible.y < 1.0;
                    nouvelle = Some(Phase::Resultat { but, t: 0.0, joueur: false });
                } else {
                    nouvelle = Some(Phase::Garde { t, cible, plongeon: plonge });
                }
            }
            Phase::Resultat { but, t, joueur } => {
                let t = t + dt;
                let txt = match (joueur, but) {
                    (true, true) => "⚽ BUUUT !",
                    (true, false) => "🧤 Arrêté…",
                    (false, true) => "😩 L'ordi marque",
                    (false, false) => "🧤 ARRÊT !",
                };
                p.text(rect.center() - Vec2::new(0.0, rect.height() * 0.25), Align2::CENTER_CENTER, txt, FontId::proportional(46.0), if but == joueur { VERT } else { ROSE });
                if t == dt {
                    // première image : on compte
                    let k = if joueur { 0 } else { 1 };
                    self.tirs[k] += 1;
                    if but {
                        self.score[k] += 1;
                    }
                    self.historique.push((joueur, but));
                }
                if t > 1.6 {
                    if let Some(g) = self.fini() {
                        if g {
                            self.victoires += 1;
                            enregistrer("tirs_au_but", &Some(self.victoires));
                        }
                        nouvelle = Some(Phase::Tir);
                        self.tirs = [99, 99];
                    } else if joueur {
                        let cible = Pos2::new((alea() * 2.0 - 1.0) * 0.85, 0.1 + alea() * 0.75);
                        nouvelle = Some(Phase::Garde { t: 0.0, cible, plongeon: None });
                    } else {
                        nouvelle = Some(Phase::Tir);
                    }
                } else {
                    nouvelle = Some(Phase::Resultat { but, t, joueur });
                }
            }
        }
        if let Some(n) = nouvelle {
            self.phase = n;
        }
        if self.tirs == [99, 99] || fin.is_some() {
            let g = self.score[0] > self.score[1];
            p.rect_filled(rect, 0.0, Color32::from_black_alpha(140));
            p.text(rect.center(), Align2::CENTER_CENTER, if g { "🏆 Tu gagnes la séance !" } else { "L'ordi gagne la séance" }, FontId::proportional(40.0), Color32::WHITE);
        }
        let _ = h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avion_vole_et_s_ecrase() {
        let mut a = Avion::new();
        for _ in 0..200 {
            a.avancer(0.02, (0.0, 0.0, 0.0));
        }
        assert!(!a.crash);
        assert!(a.pos[2] > -600.0);
        for _ in 0..2000 {
            a.avancer(0.02, (-1.0, 0.0, 0.0));
        }
        assert!(a.crash, "en piquant, on finit au sol");
        assert!(anneaux().iter().all(|(p, _)| p[1] > sol(p[0], p[2])));
    }

    #[test]
    fn circuits_et_ordi() {
        for k in 0..3 {
            let c = circuit(k);
            assert!(c.len() > 50);
            assert!(c.iter().all(|p| p.x > 0.0 && p.x < 1000.0 && p.y > 0.0 && p.y < 600.0));
        }
        let mut co = Course::new();
        co.ordi = true;
        let piste = co.piste.clone();
        for _ in 0..6000 {
            let cmd = co.pilote_ordi();
            co.voitures[1].conduire(0.02, cmd, &piste);
        }
        assert!(co.voitures[1].tours >= 1, "l'ordi fait au moins un tour en 2 minutes ({:?})", co.voitures[1]);
    }

    #[test]
    fn poissons() {
        let mut k = 0.0;
        let mut r = || {
            k = (k + 0.37) % 1.0;
            k
        };
        for prof in [0.0, 0.3, 0.6, 1.0] {
            let (p, poids) = Peche::tirer_poisson(prof, &mut r);
            assert!(poids >= POISSONS[p].3 && poids <= POISSONS[p].4);
        }
    }

    #[test]
    fn tirs() {
        assert!(arret(Pos2::new(0.1, 0.5), 0.0, 0.5));
        assert!(!arret(Pos2::new(0.9, 0.5), -0.5, 0.5));
        let mut t = TirsAuBut::new();
        t.score = [2, 0];
        t.tirs = [3, 3];
        assert_eq!(t.fini(), None);
        t.score = [2, 1];
        t.tirs = [4, 4];
        assert_eq!(t.fini(), None);
        t.score = [4, 0];
        assert_eq!(t.fini(), Some(true));
        t.score = [6, 5];
        t.tirs = [6, 6];
        assert_eq!(t.fini(), Some(true));
    }
}
