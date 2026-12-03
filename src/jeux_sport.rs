//! Jeux de balle et de tir originaux :
//! * ⛳ Golf miniature vue de dessus, 9 trous et un éditeur pour dessiner ses propres parcours ;
//! * 🎱 Billard (8 boules simplifié), à deux sur le même PC ou contre l'ordi ;
//! * 🎳 Bowling (10 manches, vrai calcul des strikes et spares) et pétanque contre l'ordi ;
//! * 💣 Bataille de chars : chacun son tour, avec le vent et un terrain qui se creuse.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::time::{Duration, Instant};

const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

fn alea() -> f32 {
    hasard(1_000_000) as f32 / 1_000_000.0
}

/// Nombre au hasard qui suit à peu près une loi normale (moyenne 0, écart-type 1).
fn gauss() -> f32 {
    (0..6).map(|_| alea()).sum::<f32>() - 3.0
}

fn pas(dernier: &mut Instant) -> f32 {
    let dt = dernier.elapsed().as_secs_f32().min(0.05);
    *dernier = Instant::now();
    dt
}

// ---------------------------------------------------------------------------------------------------
// Physique commune : des disques qui roulent, se cognent et rebondissent sur des murs.
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corps {
    pub p: Vec2,
    pub v: Vec2,
    pub r: f32,
    pub m: f32,
    pub actif: bool,
}

impl Corps {
    pub fn new(p: Vec2, r: f32, m: f32) -> Self {
        Corps { p, v: Vec2::ZERO, r, m, actif: true }
    }
}

/// Choc entre deux disques (renvoie vrai s'ils se touchaient).
pub fn choc(a: &mut Corps, b: &mut Corps, e: f32) -> bool {
    let d = b.p - a.p;
    let dist = d.length();
    let min = a.r + b.r;
    if dist >= min || dist < 1e-4 {
        return false;
    }
    let n = d / dist;
    let tot = a.m + b.m;
    let rec = min - dist;
    a.p -= n * rec * b.m / tot;
    b.p += n * rec * a.m / tot;
    let vr = (a.v - b.v).dot(n);
    if vr > 0.0 {
        let j = (1.0 + e) * vr / (1.0 / a.m + 1.0 / b.m);
        a.v -= n * j / a.m;
        b.v += n * j / b.m;
    }
    true
}

/// Rebond d'un disque sur un mur (segment a-b).
pub fn rebond(c: &mut Corps, a: Vec2, b: Vec2, e: f32) -> bool {
    let ab = b - a;
    let t = ((c.p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
    let q = a + ab * t;
    let d = c.p - q;
    let l = d.length();
    if l >= c.r || l < 1e-5 {
        return false;
    }
    let n = d / l;
    c.p = q + n * c.r;
    let vn = c.v.dot(n);
    if vn < 0.0 {
        c.v -= n * vn * (1.0 + e);
    }
    true
}

/// Freinage : une décélération constante plus un frottement proportionnel à la vitesse.
pub fn freiner(v: &mut Vec2, constant: f32, lineaire: f32, dt: f32) {
    let s = v.length();
    let perte = (constant + lineaire * s) * dt;
    if s <= perte {
        *v = Vec2::ZERO;
    } else {
        *v *= (s - perte) / s;
    }
}

fn v2(a: [f32; 2]) -> Vec2 {
    Vec2::new(a[0], a[1])
}

/// Passage monde (y vers le bas) ↔ écran, avec la même échelle sur les deux axes.
#[derive(Clone, Copy)]
struct Vue {
    o: Pos2,
    s: f32,
}

impl Vue {
    fn ajuster(rect: Rect, w: f32, h: f32) -> Self {
        let s = (rect.width() / w).min(rect.height() / h);
        Vue { o: rect.center() - Vec2::new(w, h) * s * 0.5, s }
    }
    fn e(&self, p: Vec2) -> Pos2 {
        self.o + p * self.s
    }
    fn m(&self, p: Pos2) -> Vec2 {
        (p - self.o) / self.s
    }
    fn rect(&self, r: &[f32; 4]) -> Rect {
        Rect::from_two_pos(self.e(Vec2::new(r[0], r[1])), self.e(Vec2::new(r[2], r[3])))
    }
}

fn dans(r: &[f32; 4], p: Vec2) -> bool {
    p.x >= r[0].min(r[2]) && p.x <= r[0].max(r[2]) && p.y >= r[1].min(r[3]) && p.y <= r[1].max(r[3])
}

fn distance_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

// ===================================================================================================
// ⛳ Golf miniature
// ===================================================================================================

pub const GOLF_L: f32 = 1000.0;
pub const GOLF_H: f32 = 600.0;
const BALLE_R: f32 = 8.0;
const TROU_R: f32 = 13.0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TrouGolf {
    pub murs: Vec<[f32; 4]>,
    pub eau: Vec<[f32; 4]>,
    pub sable: Vec<[f32; 4]>,
    pub depart: [f32; 2],
    pub trou: [f32; 2],
    pub par: u32,
}

impl Default for TrouGolf {
    fn default() -> Self {
        TrouGolf { murs: vec![], eau: vec![], sable: vec![], depart: [100.0, 300.0], trou: [900.0, 300.0], par: 3 }
    }
}

fn t(murs: &[[f32; 4]], eau: &[[f32; 4]], sable: &[[f32; 4]], depart: [f32; 2], trou: [f32; 2], par: u32) -> TrouGolf {
    TrouGolf { murs: murs.to_vec(), eau: eau.to_vec(), sable: sable.to_vec(), depart, trou, par }
}

/// Les 9 trous du parcours classique.
pub fn parcours_classique() -> Vec<TrouGolf> {
    vec![
        t(&[[400.0, 120.0, 400.0, 220.0], [600.0, 380.0, 600.0, 480.0]], &[], &[], [120.0, 300.0], [880.0, 300.0], 2),
        t(&[[500.0, 0.0, 500.0, 230.0], [500.0, 370.0, 500.0, 600.0]], &[], &[[700.0, 120.0, 820.0, 230.0]], [100.0, 480.0], [880.0, 140.0], 2),
        t(&[[300.0, 0.0, 300.0, 420.0], [620.0, 180.0, 620.0, 600.0]], &[], &[], [100.0, 520.0], [850.0, 100.0], 3),
        t(&[[400.0, 150.0, 450.0, 450.0]], &[], &[[650.0, 180.0, 760.0, 420.0]], [100.0, 300.0], [860.0, 300.0], 2),
        t(&[[450.0, 250.0, 560.0, 250.0], [450.0, 350.0, 560.0, 350.0]], &[[450.0, 0.0, 560.0, 250.0], [450.0, 350.0, 560.0, 600.0]], &[], [100.0, 100.0], [900.0, 500.0], 3),
        t(&[[250.0, 0.0, 250.0, 450.0], [500.0, 150.0, 500.0, 600.0], [750.0, 0.0, 750.0, 450.0]], &[], &[], [100.0, 520.0], [900.0, 520.0], 4),
        t(&[[420.0, 300.0, 500.0, 220.0], [500.0, 220.0, 580.0, 300.0], [580.0, 300.0, 500.0, 380.0], [500.0, 380.0, 420.0, 300.0]], &[[250.0, 0.0, 330.0, 170.0], [250.0, 430.0, 330.0, 600.0]], &[], [100.0, 300.0], [900.0, 300.0], 2),
        t(&[[600.0, 0.0, 800.0, 250.0], [600.0, 600.0, 800.0, 350.0], [950.0, 230.0, 950.0, 370.0]], &[], &[[300.0, 220.0, 420.0, 380.0]], [100.0, 300.0], [890.0, 300.0], 2),
        t(&[[850.0, 150.0, 850.0, 450.0]], &[[300.0, 0.0, 700.0, 200.0], [300.0, 400.0, 700.0, 600.0]], &[[460.0, 260.0, 540.0, 340.0]], [80.0, 300.0], [930.0, 300.0], 3),
    ]
}

fn bords(l: f32, h: f32) -> [[f32; 4]; 4] {
    [[0.0, 0.0, l, 0.0], [l, 0.0, l, h], [l, h, 0.0, h], [0.0, h, 0.0, 0.0]]
}

/// Ce qui arrive à la balle pendant un petit pas de temps.
#[derive(Debug, PartialEq)]
pub enum Evenement {
    Rien,
    Eau,
    Trou,
}

/// Fait avancer la balle de `dt` secondes sur le trou `tr`.
pub fn rouler(b: &mut Corps, tr: &TrouGolf, dt: f32) -> Evenement {
    let n = ((b.v.length() * dt / 3.0).ceil() as usize).clamp(1, 60);
    let d = dt / n as f32;
    let trou = v2(tr.trou);
    for _ in 0..n {
        b.p += b.v * d;
        for m in tr.murs.iter().chain(bords(GOLF_L, GOLF_H).iter()) {
            rebond(b, Vec2::new(m[0], m[1]), Vec2::new(m[2], m[3]), 0.75);
        }
        if tr.eau.iter().any(|r| dans(r, b.p)) {
            return Evenement::Eau;
        }
        let sable = tr.sable.iter().any(|r| dans(r, b.p));
        if sable {
            freiner(&mut b.v, 500.0, 1.8, d);
        } else {
            freiner(&mut b.v, 70.0, 0.55, d);
        }
        let vers = trou - b.p;
        let dist = vers.length();
        if dist < TROU_R && b.v.length() < 520.0 {
            return Evenement::Trou;
        }
        if dist < 22.0 && dist > 0.1 && b.v.length() < 150.0 {
            b.v += vers / dist * 260.0 * d; // la balle « tombe » vers le trou
        }
    }
    Evenement::Rien
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum OutilGolf {
    Mur,
    Eau,
    Sable,
    Depart,
    Trou,
    Gomme,
}

pub struct Golf {
    classique: Vec<TrouGolf>,
    perso: Vec<TrouGolf>,
    mode_perso: bool,
    editeur: bool,
    n: usize,
    balle: Corps,
    avant: Vec2,
    coups: Vec<u32>,
    vise: bool,
    rentre: Option<Instant>,
    fini: bool,
    record: Option<u32>,
    dernier: Instant,
    outil: OutilGolf,
    trace: Option<Vec2>,
    ed_n: usize,
    msg: String,
}

impl Golf {
    pub fn new() -> Self {
        let classique = parcours_classique();
        let mut g = Golf {
            balle: Corps::new(v2(classique[0].depart), BALLE_R, 1.0),
            classique,
            perso: charger("golf_parcours"),
            mode_perso: false,
            editeur: false,
            n: 0,
            avant: Vec2::ZERO,
            coups: vec![],
            vise: false,
            rentre: None,
            fini: false,
            record: charger("golf_record"),
            dernier: Instant::now(),
            outil: OutilGolf::Mur,
            trace: None,
            ed_n: 0,
            msg: String::new(),
        };
        g.recommencer();
        g
    }

    fn parcours(&self) -> &Vec<TrouGolf> {
        if self.mode_perso { &self.perso } else { &self.classique }
    }

    fn recommencer(&mut self) {
        self.n = 0;
        self.coups = vec![0; self.parcours().len()];
        self.fini = self.parcours().is_empty();
        self.placer();
    }

    fn placer(&mut self) {
        if let Some(tr) = self.parcours().get(self.n) {
            self.balle = Corps::new(v2(tr.depart), BALLE_R, 1.0);
            self.avant = self.balle.p;
        }
        self.rentre = None;
    }

    fn suivant(&mut self) {
        self.n += 1;
        if self.n >= self.parcours().len() {
            self.fini = true;
            let total: u32 = self.coups.iter().sum();
            if !self.mode_perso && self.record.map_or(true, |r| total < r) {
                self.record = Some(total);
                enregistrer("golf_record", &self.record);
                self.msg = format!("🏆 Nouveau record : {total} coups !");
            }
        } else {
            self.placer();
        }
    }

    fn dessiner(p: &egui::Painter, v: &Vue, tr: &TrouGolf) {
        p.rect_filled(v.rect(&[0.0, 0.0, GOLF_L, GOLF_H]), 6.0, Color32::from_rgb(70, 150, 80));
        for k in 0..10 {
            let y = GOLF_H * k as f32 / 10.0;
            p.rect_filled(v.rect(&[0.0, y, GOLF_L, y + GOLF_H / 20.0]), 0.0, Color32::from_white_alpha(6));
        }
        for r in &tr.sable {
            p.rect_filled(v.rect(r), 10.0 * v.s, Color32::from_rgb(225, 200, 140));
        }
        for r in &tr.eau {
            p.rect_filled(v.rect(r), 6.0 * v.s, Color32::from_rgb(60, 130, 210));
        }
        p.rect_stroke(v.rect(&[0.0, 0.0, GOLF_L, GOLF_H]), 6.0, Stroke::new(8.0 * v.s, Color32::from_rgb(120, 80, 50)), egui::StrokeKind::Outside);
        for m in &tr.murs {
            p.line_segment([v.e(Vec2::new(m[0], m[1])), v.e(Vec2::new(m[2], m[3]))], Stroke::new((8.0 * v.s).max(2.0), Color32::from_rgb(120, 80, 50)));
            p.circle_filled(v.e(Vec2::new(m[0], m[1])), 4.0 * v.s, Color32::from_rgb(120, 80, 50));
            p.circle_filled(v.e(Vec2::new(m[2], m[3])), 4.0 * v.s, Color32::from_rgb(120, 80, 50));
        }
        let c = v.e(v2(tr.trou));
        p.circle_filled(c, TROU_R * v.s, Color32::from_rgb(20, 30, 20));
        p.line_segment([c, c - Vec2::new(0.0, 45.0 * v.s)], Stroke::new(2.0f32, Color32::WHITE));
        p.add(Shape::convex_polygon(vec![c - Vec2::new(0.0, 45.0 * v.s), c - Vec2::new(-24.0 * v.s, 38.0 * v.s), c - Vec2::new(0.0, 31.0 * v.s)], Color32::RED, Stroke::NONE));
        p.circle_stroke(v.e(v2(tr.depart)), 14.0 * v.s, Stroke::new(1.5f32, Color32::from_white_alpha(90)));
    }

    fn ui_editeur(&mut self, ui: &mut egui::Ui) {
        if self.perso.is_empty() {
            self.perso.push(TrouGolf::default());
        }
        self.ed_n = self.ed_n.min(self.perso.len() - 1);
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Trou {} sur {}", self.ed_n + 1, self.perso.len())).strong());
            if ui.button("◀").clicked() && self.ed_n > 0 {
                self.ed_n -= 1;
            }
            if ui.button("▶").clicked() && self.ed_n + 1 < self.perso.len() {
                self.ed_n += 1;
            }
            if ui.button("＋ Nouveau trou").clicked() {
                self.perso.push(TrouGolf::default());
                self.ed_n = self.perso.len() - 1;
                change = true;
            }
            if ui.add_enabled(self.perso.len() > 1, egui::Button::new("🗑 Supprimer ce trou")).clicked() {
                self.perso.remove(self.ed_n);
                self.ed_n = self.ed_n.saturating_sub(1);
                change = true;
            }
            if ui.button("📋 Copier un trou classique").clicked() {
                let k = self.ed_n % self.classique.len();
                self.perso[self.ed_n] = self.classique[k].clone();
                change = true;
            }
            ui.label("Par :");
            let mut par = self.perso[self.ed_n].par;
            if ui.add(egui::DragValue::new(&mut par).range(1..=9)).changed() {
                self.perso[self.ed_n].par = par;
                change = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (o, txt) in [
                (OutilGolf::Mur, "🧱 Mur (glisser)"),
                (OutilGolf::Eau, "💧 Eau (glisser)"),
                (OutilGolf::Sable, "🏖 Sable (glisser)"),
                (OutilGolf::Depart, "⚪ Départ (clic)"),
                (OutilGolf::Trou, "⛳ Trou (clic)"),
                (OutilGolf::Gomme, "🧽 Gomme (clic)"),
            ] {
                ui.selectable_value(&mut self.outil, o, txt);
            }
        });
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 40.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click_and_drag());
        let v = Vue::ajuster(r.rect.shrink(8.0), GOLF_L, GOLF_H);
        let limite = |q: Vec2| Vec2::new(q.x.clamp(0.0, GOLF_L), q.y.clamp(0.0, GOLF_H));
        let tr = &mut self.perso[self.ed_n];
        let souris = r.interact_pointer_pos().map(|q| limite(v.m(q)));
        if r.drag_started() {
            self.trace = souris;
        }
        if r.drag_stopped() {
            if let (Some(a), Some(b)) = (self.trace.take(), r.interact_pointer_pos().or(r.hover_pos()).map(|q| limite(v.m(q)))) {
                if (b - a).length() > 8.0 {
                    let x = [a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y)];
                    match self.outil {
                        OutilGolf::Mur => tr.murs.push([a.x, a.y, b.x, b.y]),
                        OutilGolf::Eau => tr.eau.push(x),
                        OutilGolf::Sable => tr.sable.push(x),
                        _ => {}
                    }
                    change = true;
                }
            }
        }
        if r.clicked() {
            if let Some(q) = souris {
                match self.outil {
                    OutilGolf::Depart => tr.depart = [q.x, q.y],
                    OutilGolf::Trou => tr.trou = [q.x, q.y],
                    OutilGolf::Gomme => {
                        if let Some(k) = tr.murs.iter().position(|m| distance_segment(q, Vec2::new(m[0], m[1]), Vec2::new(m[2], m[3])) < 14.0) {
                            tr.murs.remove(k);
                        } else if let Some(k) = tr.eau.iter().position(|e| dans(e, q)) {
                            tr.eau.remove(k);
                        } else if let Some(k) = tr.sable.iter().position(|e| dans(e, q)) {
                            tr.sable.remove(k);
                        }
                    }
                    _ => {}
                }
                change = true;
            }
        }
        Golf::dessiner(&p, &v, tr);
        p.circle_filled(v.e(v2(tr.depart)), BALLE_R * v.s, Color32::WHITE);
        if let (Some(a), Some(b)) = (self.trace, r.hover_pos().or(r.interact_pointer_pos()).map(|q| limite(v.m(q)))) {
            match self.outil {
                OutilGolf::Mur => {
                    p.line_segment([v.e(a), v.e(b)], Stroke::new(8.0 * v.s, Color32::from_rgba_unmultiplied(120, 80, 50, 160)));
                }
                _ => {
                    p.rect_stroke(Rect::from_two_pos(v.e(a), v.e(b)), 4.0, Stroke::new(2.0f32, Color32::WHITE), egui::StrokeKind::Inside);
                }
            }
        }
        if change {
            enregistrer("golf_parcours", &self.perso);
        }
        ui.weak("Ton parcours est enregistré tout seul. Passe sur « Mon parcours » pour y jouer.");
    }
}

impl Outil for Golf {
    fn nom(&self) -> &'static str {
        "⛳ Golf miniature"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        ui.horizontal_wrapped(|ui| {
            let avant = (self.mode_perso, self.editeur);
            ui.selectable_value(&mut self.mode_perso, false, "⛳ Parcours classique");
            ui.selectable_value(&mut self.mode_perso, true, "🎨 Mon parcours");
            ui.separator();
            ui.toggle_value(&mut self.editeur, "✏ Éditeur");
            if self.editeur {
                self.mode_perso = true;
            }
            if avant != (self.mode_perso, self.editeur) {
                self.msg.clear();
                self.recommencer();
            }
            if !self.editeur && ui.button("↺ Recommencer").clicked() {
                self.msg.clear();
                self.recommencer();
            }
            if let Some(r) = self.record {
                ui.label(RichText::new(format!("🏆 Record du parcours classique : {r} coups")).color(OR));
            }
        });
        if self.editeur {
            self.ui_editeur(ui);
            return;
        }
        if self.parcours().is_empty() {
            ui.label("Ton parcours est vide : ouvre l'✏ Éditeur pour dessiner tes trous.");
            return;
        }
        // carte des scores
        ui.horizontal_wrapped(|ui| {
            let par: u32 = self.parcours().iter().map(|t| t.par).sum();
            for k in 0..self.parcours().len() {
                let c = self.coups[k];
                let p = self.parcours()[k].par;
                let txt = if k < self.n || self.fini { format!("{}:{}", k + 1, c) } else if k == self.n { format!("{}:{}…", k + 1, c) } else { format!("{}:–", k + 1) };
                let coul = if k >= self.n && !self.fini { Color32::GRAY } else if c < p { VERT } else if c == p { Color32::WHITE } else { Color32::from_rgb(240, 150, 120) };
                ui.label(RichText::new(txt).color(coul).monospace());
            }
            let total: u32 = self.coups.iter().sum();
            ui.label(RichText::new(format!("Total {total} (par {par})")).strong());
        });
        if self.fini {
            let total: u32 = self.coups.iter().sum();
            let par: u32 = self.parcours().iter().map(|t| t.par).sum();
            ui.label(RichText::new(format!("Parcours terminé en {total} coups ({:+} par rapport au par). {}", total as i32 - par as i32, self.msg)).size(20.0).color(OR));
            return;
        }
        let tr = self.parcours()[self.n].clone();
        ui.weak(format!("Trou {} · par {} · Appuie sur la balle et tire en arrière comme un lance-pierre, puis relâche. L'eau coûte un coup, le sable freine.", self.n + 1, tr.par));
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click_and_drag());
        let v = Vue::ajuster(r.rect.shrink(8.0), GOLF_L, GOLF_H);
        // physique
        let arret = self.balle.v.length() < 3.0;
        if let Some(t0) = self.rentre {
            if t0.elapsed() > Duration::from_millis(1300) {
                self.suivant();
                return;
            }
        } else if !arret {
            match rouler(&mut self.balle, &tr, dt) {
                Evenement::Eau => {
                    self.balle = Corps::new(self.avant, BALLE_R, 1.0);
                    self.coups[self.n] += 1;
                }
                Evenement::Trou => {
                    self.rentre = Some(Instant::now());
                    self.balle.v = Vec2::ZERO;
                }
                Evenement::Rien => {}
            }
        } else {
            self.balle.v = Vec2::ZERO;
            if self.coups[self.n] >= 10 {
                self.suivant();
                return;
            }
        }
        // tir
        let balle_e = v.e(self.balle.p);
        if arret && self.rentre.is_none() {
            if r.drag_started() {
                if let Some(q) = r.interact_pointer_pos() {
                    self.vise = (q - balle_e).length() < 60.0;
                }
            }
            if self.vise {
                if let Some(q) = r.interact_pointer_pos() {
                    let tire = balle_e - q;
                    let f = (tire.length() / 160.0).min(1.0);
                    let dir = tire.normalized();
                    if r.drag_stopped() {
                        if f > 0.03 {
                            self.avant = self.balle.p;
                            self.balle.v = dir * f * 950.0;
                            self.coups[self.n] += 1;
                        }
                        self.vise = false;
                    } else {
                        let coul = Color32::from_rgb((80.0 + 175.0 * f) as u8, (220.0 - 150.0 * f) as u8, 80);
                        for k in 1..=12 {
                            let a = balle_e + dir * (k as f32 * 14.0 * f * 1.6 + 10.0);
                            p.circle_filled(a, 2.5, coul);
                        }
                        p.line_segment([balle_e, q], Stroke::new(1.0f32, Color32::from_white_alpha(80)));
                    }
                }
                if !r.dragged() && !r.drag_stopped() {
                    self.vise = false;
                }
            }
        }
        Golf::dessiner(&p, &v, &tr);
        if self.rentre.is_none() {
            p.circle_filled(balle_e + Vec2::new(1.5, 2.0), BALLE_R * v.s, Color32::from_black_alpha(60));
            p.circle_filled(balle_e, BALLE_R * v.s, Color32::WHITE);
        } else {
            let c = self.coups[self.n];
            let mot = match c as i32 - tr.par as i32 {
                _ if c == 1 => "Trou en un ! 🎉",
                i32::MIN..=-2 => "Eagle !",
                -1 => "Birdie !",
                0 => "Par",
                1 => "Bogey",
                _ => "Dans le trou",
            };
            p.text(r.rect.center(), Align2::CENTER_CENTER, format!("{mot} ({c} coup{})", if c > 1 { "s" } else { "" }), FontId::proportional(32.0), Color32::WHITE);
        }
    }
}

// ===================================================================================================
// 🎱 Billard
// ===================================================================================================

pub const TABLE_L: f32 = 1000.0;
pub const TABLE_H: f32 = 500.0;
const BILLE_R: f32 = 11.0;
const POCHES: [(f32, f32, f32); 6] = [(0.0, 0.0, 30.0), (500.0, -2.0, 24.0), (1000.0, 0.0, 30.0), (0.0, 500.0, 30.0), (500.0, 502.0, 24.0), (1000.0, 500.0, 30.0)];
const COULEURS_BILLES: [Color32; 8] = [
    Color32::WHITE,
    Color32::from_rgb(245, 200, 40),
    Color32::from_rgb(40, 90, 200),
    Color32::from_rgb(210, 40, 40),
    Color32::from_rgb(110, 50, 160),
    Color32::from_rgb(245, 130, 30),
    Color32::from_rgb(30, 140, 70),
    Color32::from_rgb(120, 40, 30),
];

/// Vrai pour les pleines (1 à 7), faux pour les rayées (9 à 15).
fn pleine(k: usize) -> bool {
    (1..=7).contains(&k)
}

#[derive(Clone, PartialEq, Debug)]
enum EtatBillard {
    Viser,
    Charge(Instant),
    Roule { premier: Option<usize>, empochees: Vec<usize> },
    PlaceBlanche,
    Fin(usize),
}

pub struct Billard {
    pub billes: Vec<Corps>,
    pub tour: usize,
    /// groupe de chaque joueur : Some(true) = pleines, Some(false) = rayées
    pub groupes: [Option<bool>; 2],
    pub ordi: bool,
    etat: EtatBillard,
    msg: String,
    dernier: Instant,
    attente: Option<Instant>,
    vise: Vec2,
    victoires: u32,
}

pub fn triangle() -> Vec<Corps> {
    let mut v = vec![Corps::new(Vec2::new(250.0, 250.0), BILLE_R, 1.0)];
    let mut ordre: Vec<usize> = (1..=15).filter(|k| *k != 8).collect();
    for i in (1..ordre.len()).rev() {
        ordre.swap(i, hasard(i as u64 + 1) as usize);
    }
    ordre.insert(4, 8); // la noire au milieu du triangle
    let mut places = vec![Vec2::ZERO; 16];
    let mut k = 0;
    for rang in 0..5 {
        for j in 0..=rang {
            let x = 720.0 + rang as f32 * BILLE_R * 1.75;
            let y = 250.0 + (j as f32 - rang as f32 / 2.0) * (BILLE_R * 2.0 + 0.6);
            places[ordre[k]] = Vec2::new(x, y);
            k += 1;
        }
    }
    for p in places.iter().skip(1) {
        v.push(Corps::new(*p, BILLE_R, 1.0));
    }
    v
}

impl Billard {
    pub fn new() -> Self {
        Billard { billes: triangle(), tour: 0, groupes: [None; 2], ordi: true, etat: EtatBillard::Viser, msg: "À toi de casser !".into(), dernier: Instant::now(), attente: None, vise: Vec2::new(1.0, 0.0), victoires: charger::<Option<u32>>("billard_victoires").unwrap_or(0) }
    }

    fn nouvelle(&mut self) {
        let (ordi, victoires) = (self.ordi, self.victoires);
        *self = Billard::new();
        self.ordi = ordi;
        self.victoires = victoires;
    }

    fn joueur(&self, k: usize) -> String {
        if self.ordi { if k == 0 { "Toi".into() } else { "L'ordi".into() } } else { format!("Joueur {}", k + 1) }
    }

    fn restantes(&self, groupe: bool) -> usize {
        (1..16).filter(|k| *k != 8 && pleine(*k) == groupe && self.billes[*k].actif).count()
    }

    fn arrete(&self) -> bool {
        self.billes.iter().all(|b| !b.actif || b.v.length() < 2.0)
    }

    /// Avance la table d'un pas : renvoie la première bille touchée et les billes empochées.
    pub fn physique(&mut self, dt: f32, premier: &mut Option<usize>, empochees: &mut Vec<usize>) {
        let vmax = self.billes.iter().map(|b| b.v.length()).fold(0.0, f32::max);
        let n = ((vmax * dt / 4.0).ceil() as usize).clamp(1, 80);
        let d = dt / n as f32;
        for _ in 0..n {
            for b in self.billes.iter_mut().filter(|b| b.actif) {
                b.p += b.v * d;
                freiner(&mut b.v, 110.0, 0.25, d);
            }
            for i in 0..16 {
                for j in i + 1..16 {
                    if !self.billes[i].actif || !self.billes[j].actif {
                        continue;
                    }
                    let (a, b) = self.billes.split_at_mut(j);
                    if choc(&mut a[i], &mut b[0], 0.95) && i == 0 && premier.is_none() {
                        *premier = Some(j);
                    }
                }
            }
            for (k, b) in self.billes.iter_mut().enumerate() {
                if !b.actif {
                    continue;
                }
                if POCHES.iter().any(|(x, y, r)| (b.p - Vec2::new(*x, *y)).length() < *r) {
                    b.actif = false;
                    b.v = Vec2::ZERO;
                    empochees.push(k);
                    continue;
                }
                for m in bords(TABLE_L, TABLE_H) {
                    rebond(b, Vec2::new(m[0], m[1]), Vec2::new(m[2], m[3]), 0.8);
                }
            }
        }
    }

    /// Règles à la fin d'un coup.
    pub fn arbitrer(&mut self, premier: Option<usize>, empochees: &[usize]) {
        let j = self.tour;
        let autre = 1 - j;
        let groupe = self.groupes[j];
        let mien_avant = groupe.map(|g| self.restantes(g) + empochees.iter().filter(|k| **k != 0 && **k != 8 && pleine(**k) == g).count());
        let blanche = empochees.contains(&0);
        let faute = blanche
            || match (premier, groupe) {
                (None, _) => true,
                (Some(8), Some(_)) => mien_avant != Some(0),
                (Some(8), None) => true,
                (Some(k), Some(g)) => pleine(k) != g,
                _ => false,
            };
        if empochees.contains(&8) {
            let gagne = !faute && mien_avant == Some(0);
            let g = if gagne { j } else { autre };
            self.etat = EtatBillard::Fin(g);
            self.msg = if gagne { format!("{} empoche la noire et gagne ! 🎉", self.joueur(j)) } else { format!("Noire empochée trop tôt ou avec une faute : {} gagne.", self.joueur(autre)) };
            if self.ordi && g == 0 {
                self.victoires += 1;
                enregistrer("billard_victoires", &Some(self.victoires));
            }
            return;
        }
        // attribution des groupes à la première bille empochée
        if groupe.is_none() && !faute {
            if let Some(k) = empochees.iter().find(|k| **k != 0) {
                self.groupes[j] = Some(pleine(*k));
                self.groupes[autre] = Some(!pleine(*k));
            }
        }
        let bonne = self.groupes[j].map_or(false, |g| empochees.iter().any(|k| *k != 0 && pleine(*k) == g));
        if faute {
            self.tour = autre;
            self.msg = format!("Faute ! {} a la bille en main : clique pour la poser.", self.joueur(autre));
            self.billes[0].actif = false;
            self.etat = EtatBillard::PlaceBlanche;
        } else if bonne {
            self.msg = format!("Bien joué, {} rejoue.", self.joueur(j));
            self.etat = EtatBillard::Viser;
        } else {
            self.tour = autre;
            self.msg = format!("À {} de jouer.", self.joueur(autre).to_lowercase());
            self.etat = EtatBillard::Viser;
        }
    }

    fn libre(&self, p: Vec2) -> bool {
        p.x > BILLE_R && p.x < TABLE_L - BILLE_R && p.y > BILLE_R && p.y < TABLE_H - BILLE_R && self.billes.iter().skip(1).all(|b| !b.actif || (b.p - p).length() > BILLE_R * 2.2)
    }

    fn chemin_libre(&self, a: Vec2, b: Vec2, sauf: &[usize]) -> bool {
        self.billes.iter().enumerate().all(|(k, c)| !c.actif || sauf.contains(&k) || distance_segment(c.p, a, b) > BILLE_R * 2.0)
    }

    /// Le meilleur coup de l'ordi depuis la blanche : (direction, vitesse, qualité).
    pub fn meilleur_coup(&self) -> (Vec2, f32, f32) {
        let blanche = self.billes[0].p;
        let g = self.groupes[self.tour];
        let cibles: Vec<usize> = (1..16).filter(|k| self.billes[*k].actif && match g { Some(g) => if self.restantes(g) == 0 { *k == 8 } else { *k != 8 && pleine(*k) == g }, None => *k != 8 }).collect();
        let mut meilleur = (Vec2::ZERO, 0.0, -1.0);
        let dec = 2.0 * 140.0;
        for k in &cibles {
            let c = self.billes[*k].p;
            for (x, y, _) in POCHES {
                let poche = Vec2::new(x, y);
                let vers = (poche - c).normalized();
                let fantome = c - vers * BILLE_R * 2.0;
                let tir = fantome - blanche;
                let cos = tir.normalized().dot(vers);
                if cos < 0.25 || !self.chemin_libre(blanche, fantome, &[0, *k]) || !self.chemin_libre(c, poche, &[*k]) {
                    continue;
                }
                let (d1, d2) = (tir.length(), (poche - c).length());
                let note = cos * cos * 1000.0 / (d1 + d2 + 200.0);
                if note > meilleur.2 {
                    let v = ((dec * (d2 + 80.0)) / (cos * cos) + dec * d1).sqrt().min(1500.0);
                    meilleur = (tir.normalized(), v, note);
                }
            }
        }
        if meilleur.2 < 0.0 {
            // pas de coup franc : on tape la plus proche de son groupe
            if let Some(k) = cibles.iter().min_by(|a, b| (self.billes[**a].p - blanche).length().total_cmp(&(self.billes[**b].p - blanche).length())) {
                meilleur = ((self.billes[*k].p - blanche).normalized(), 700.0, 0.0);
            } else {
                meilleur = (Vec2::new(1.0, 0.0), 800.0, 0.0);
            }
        }
        meilleur
    }

    fn tirer(&mut self, dir: Vec2, v: f32) {
        self.billes[0].v = dir * v;
        self.etat = EtatBillard::Roule { premier: None, empochees: vec![] };
    }
}

impl Outil for Billard {
    fn nom(&self) -> &'static str {
        "🎱 Billard"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(self.ordi, "🤖 Contre l'ordi").clicked() && !self.ordi {
                self.ordi = true;
                self.nouvelle();
            }
            if ui.selectable_label(!self.ordi, "👥 À deux").clicked() && self.ordi {
                self.ordi = false;
                self.nouvelle();
            }
            if ui.button("↺ Nouvelle partie").clicked() {
                self.nouvelle();
            }
            if self.ordi {
                ui.label(RichText::new(format!("🏆 {} victoire(s) contre l'ordi", self.victoires)).color(OR));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for j in 0..2 {
                let g = match self.groupes[j] {
                    Some(true) => format!("pleines (reste {})", self.restantes(true)),
                    Some(false) => format!("rayées (reste {})", self.restantes(false)),
                    None => "groupe pas encore choisi".into(),
                };
                let txt = RichText::new(format!("{}{} : {g}", if self.tour == j { "▶ " } else { "" }, self.joueur(j))).size(16.0);
                ui.label(if self.tour == j { txt.strong().color(OR) } else { txt });
                ui.add_space(20.0);
            }
        });
        ui.label(&self.msg);
        ui.weak("Vise avec la souris, maintiens le clic pour doser la force, relâche pour tirer. Empoche ton groupe puis la noire.");
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click_and_drag());
        let v = Vue::ajuster(r.rect.shrink(30.0), TABLE_L, TABLE_H);
        let souris = r.hover_pos().or(r.interact_pointer_pos()).map(|q| v.m(q));
        let tour_ordi = self.ordi && self.tour == 1;
        let bas = r.is_pointer_button_down_on();
        let mut etat = self.etat.clone();
        match &mut etat {
            EtatBillard::Viser => {
                if tour_ordi {
                    let t0 = *self.attente.get_or_insert_with(Instant::now);
                    if t0.elapsed() > Duration::from_millis(900) {
                        self.attente = None;
                        let (dir, vit, _) = self.meilleur_coup();
                        let a = gauss() * 0.012;
                        let dir = Vec2::new(dir.x * a.cos() - dir.y * a.sin(), dir.x * a.sin() + dir.y * a.cos());
                        self.vise = dir;
                        self.tirer(dir, vit * (1.0 + gauss() * 0.03));
                        etat = self.etat.clone();
                    }
                } else {
                    if let Some(s) = souris {
                        let d = s - self.billes[0].p;
                        if d.length() > 1.0 {
                            self.vise = d.normalized();
                        }
                    }
                    if bas {
                        etat = EtatBillard::Charge(Instant::now());
                    }
                }
            }
            EtatBillard::Charge(t0) => {
                if let Some(s) = souris {
                    let d = s - self.billes[0].p;
                    if d.length() > 1.0 {
                        self.vise = d.normalized();
                    }
                }
                let f = 1.0 - ((t0.elapsed().as_secs_f32() * 0.6) % 2.0 - 1.0).abs();
                if !bas {
                    self.tirer(self.vise, 60.0 + f * 1440.0);
                    etat = self.etat.clone();
                } else {
                    let j = Rect::from_min_size(r.rect.left_top() + Vec2::new(10.0, 6.0), Vec2::new(200.0, 12.0));
                    p.rect_filled(j, 4.0, Color32::from_black_alpha(120));
                    p.rect_filled(Rect::from_min_size(j.min, Vec2::new(200.0 * f, 12.0)), 4.0, if f > 0.8 { Color32::RED } else { VERT });
                }
            }
            EtatBillard::Roule { premier, empochees } => {
                self.physique(dt, premier, empochees);
                if self.arrete() {
                    let (pr, em) = (*premier, empochees.clone());
                    for b in self.billes.iter_mut() {
                        b.v = Vec2::ZERO;
                    }
                    self.arbitrer(pr, &em);
                    etat = self.etat.clone();
                }
            }
            EtatBillard::PlaceBlanche => {
                if tour_ordi {
                    let t0 = *self.attente.get_or_insert_with(Instant::now);
                    if t0.elapsed() > Duration::from_millis(700) {
                        self.attente = None;
                        let mut mieux = (Vec2::new(250.0, 250.0), -2.0);
                        for _ in 0..40 {
                            let q = Vec2::new(40.0 + alea() * 920.0, 40.0 + alea() * 420.0);
                            if !self.libre(q) {
                                continue;
                            }
                            self.billes[0] = Corps::new(q, BILLE_R, 1.0);
                            let n = self.meilleur_coup().2;
                            if n > mieux.1 {
                                mieux = (q, n);
                            }
                        }
                        let mut q = mieux.0;
                        while !self.libre(q) {
                            q = Vec2::new(40.0 + alea() * 920.0, 40.0 + alea() * 420.0);
                        }
                        self.billes[0] = Corps::new(q, BILLE_R, 1.0);
                        etat = EtatBillard::Viser;
                    }
                } else if let Some(s) = souris {
                    if self.libre(s) {
                        p.circle_stroke(v.e(s), BILLE_R * v.s, Stroke::new(2.0f32, Color32::WHITE));
                        if r.clicked() {
                            self.billes[0] = Corps::new(s, BILLE_R, 1.0);
                            etat = EtatBillard::Viser;
                        }
                    }
                }
            }
            EtatBillard::Fin(_) => {}
        }
        self.etat = etat;
        // dessin
        let table = v.rect(&[0.0, 0.0, TABLE_L, TABLE_H]);
        p.rect_filled(table.expand(26.0 * v.s), 14.0 * v.s, Color32::from_rgb(100, 60, 35));
        p.rect_filled(table, 0.0, Color32::from_rgb(30, 120, 70));
        p.line_segment([v.e(Vec2::new(250.0, 0.0)), v.e(Vec2::new(250.0, TABLE_H))], Stroke::new(1.0f32, Color32::from_white_alpha(40)));
        for (x, y, rr) in POCHES {
            p.circle_filled(v.e(Vec2::new(x, y)), rr * 0.85 * v.s, Color32::from_rgb(15, 15, 15));
        }
        for (k, b) in self.billes.iter().enumerate() {
            if !b.actif {
                continue;
            }
            let c = v.e(b.p);
            let rr = BILLE_R * v.s;
            p.circle_filled(c + Vec2::splat(1.5), rr, Color32::from_black_alpha(70));
            match k {
                0 => {
                    p.circle_filled(c, rr, Color32::from_rgb(250, 250, 240));
                }
                8 => {
                    p.circle_filled(c, rr, Color32::from_rgb(20, 20, 20));
                }
                1..=7 => {
                    p.circle_filled(c, rr, COULEURS_BILLES[k]);
                }
                _ => {
                    p.circle_filled(c, rr, Color32::from_rgb(250, 250, 240));
                    p.rect_filled(Rect::from_center_size(c, Vec2::new(rr * 1.9, rr * 1.1)), rr * 0.4, COULEURS_BILLES[k - 8]);
                }
            }
            if k != 0 && rr > 6.0 {
                p.circle_filled(c, rr * 0.45, Color32::WHITE);
                p.text(c, Align2::CENTER_CENTER, k.to_string(), FontId::proportional(rr * 0.65), Color32::BLACK);
            }
        }
        // queue et ligne de visée
        if matches!(self.etat, EtatBillard::Viser | EtatBillard::Charge(_)) && self.billes[0].actif && !(tour_ordi && self.attente.is_none()) {
            let c = v.e(self.billes[0].p);
            let recul = if let EtatBillard::Charge(t0) = &self.etat { 1.0 - ((t0.elapsed().as_secs_f32() * 0.6) % 2.0 - 1.0).abs() } else { 0.0 };
            let d = self.vise;
            p.line_segment([c + d * 14.0 * v.s, c + d * 400.0 * v.s], Stroke::new(1.0f32, Color32::from_white_alpha(70)));
            let a = c - d * (16.0 + recul * 40.0) * v.s;
            p.line_segment([a, a - d * 320.0 * v.s], Stroke::new(6.0 * v.s, Color32::from_rgb(210, 170, 110)));
        }
        if let EtatBillard::Fin(_) = self.etat {
            p.text(table.center(), Align2::CENTER_CENTER, &self.msg, FontId::proportional(26.0), Color32::WHITE);
        }
    }
}

// ===================================================================================================
// 🎳 Bowling et pétanque
// ===================================================================================================

/// Score cumulé de chaque manche (None si on ne peut pas encore le calculer).
pub fn scores_bowling(l: &[u32]) -> Vec<Option<u32>> {
    let mut out = vec![];
    let mut i = 0;
    let mut tot = 0;
    let mut ok = true;
    for _ in 0..10 {
        if i >= l.len() {
            break;
        }
        let (bonus, avance) = if l[i] == 10 {
            (2, 1)
        } else if i + 1 < l.len() && l[i] + l[i + 1] == 10 {
            (1, 2)
        } else if i + 1 < l.len() {
            (0, 2)
        } else {
            out.push(None);
            break;
        };
        let lus = avance + bonus;
        if ok && i + lus <= l.len() {
            tot += l[i..i + lus].iter().sum::<u32>();
            out.push(Some(tot));
        } else {
            ok = false;
            out.push(None);
        }
        i += avance;
    }
    out
}

/// Où en est la partie : (manche 0..9, lancer dans la manche, quilles neuves, partie finie).
pub fn position_bowling(l: &[u32]) -> (usize, usize, bool, bool) {
    let mut i = 0;
    for f in 0..9 {
        if i >= l.len() {
            return (f, 0, true, false);
        }
        if l[i] == 10 {
            i += 1;
            continue;
        }
        if i + 1 >= l.len() {
            return (f, 1, false, false);
        }
        i += 2;
    }
    let r = &l[i.min(l.len())..];
    match r.len() {
        0 => (9, 0, true, false),
        1 => (9, 1, r[0] == 10, false),
        2 => {
            if r[0] == 10 || r[0] + r[1] == 10 {
                (9, 2, (r[0] == 10 && r[1] == 10) || (r[0] < 10 && r[0] + r[1] == 10), false)
            } else {
                (9, 2, false, true)
            }
        }
        _ => (9, 3, false, true),
    }
}

const PISTE_X: f32 = 52.0;
const PISTE_Y: f32 = 1800.0;
const QUILLE_R: f32 = 6.0;
const BOULE_R: f32 = 11.0;

fn places_quilles() -> Vec<Vec2> {
    let mut v = vec![];
    for rang in 0..4 {
        for j in 0..=rang {
            v.push(Vec2::new((j as f32 - rang as f32 / 2.0) * 30.5, 1500.0 + rang as f32 * 26.4));
        }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum EtatBowling {
    Pret,
    Roule { t: f32, rigole: bool },
    Bilan(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Equipe {
    Toi,
    Ordi,
}

#[derive(Clone, PartialEq, Debug)]
enum EtatPetanque {
    /// à qui de lancer
    Lancer(Equipe),
    /// boule en l'air : de, vers, temps, vitesse au sol, équipe
    Vol { de: Vec2, vers: Vec2, t: f32, v: Vec2, equipe: Equipe },
    Roule,
    FinMene(String, f32),
    Fin(String),
}

pub struct Boulodrome {
    onglet: usize,
    // bowling
    lancers: Vec<u32>,
    quilles: Vec<Corps>,
    tombees: Vec<bool>,
    boule: Corps,
    eb: EtatBowling,
    effet: f32,
    appui: Option<Pos2>,
    avant: usize,
    record: u32,
    // pétanque
    cochonnet: Corps,
    boules: Vec<(Corps, Equipe)>,
    restantes: [u32; 2],
    points: [u32; 2],
    ep: EtatPetanque,
    mode_tir: bool,
    niveau: usize,
    attente: Option<Instant>,
    msg: String,
    dernier: Instant,
}

pub const TERRAIN_L: f32 = 1300.0;
pub const TERRAIN_H: f32 = 500.0;
const CERCLE: Vec2 = Vec2::new(90.0, 250.0);
const BOULE_P: f32 = 12.0;

impl Boulodrome {
    pub fn new() -> Self {
        let mut b = Boulodrome {
            onglet: 0,
            lancers: vec![],
            quilles: vec![],
            tombees: vec![],
            boule: Corps::new(Vec2::new(0.0, 30.0), BOULE_R, 7.0),
            eb: EtatBowling::Pret,
            effet: 0.0,
            appui: None,
            avant: 10,
            record: charger::<Option<u32>>("bowling_record").unwrap_or(0),
            cochonnet: Corps::new(Vec2::ZERO, 5.0, 0.3),
            boules: vec![],
            restantes: [3, 3],
            points: [0, 0],
            ep: EtatPetanque::Lancer(Equipe::Toi),
            mode_tir: false,
            niveau: 1,
            attente: None,
            msg: String::new(),
            dernier: Instant::now(),
        };
        b.relever();
        b.nouvelle_mene(Equipe::Toi);
        b
    }

    fn relever(&mut self) {
        self.quilles = places_quilles().into_iter().map(|p| Corps::new(p, QUILLE_R, 1.5)).collect();
        self.tombees = vec![false; 10];
    }

    fn debout(&self) -> usize {
        (0..10).filter(|k| !self.tombees[*k]).count()
    }

    /// Avance la piste de bowling d'un pas.
    pub fn physique_bowling(&mut self, dt: f32, rigole: &mut bool) {
        let n = 12;
        let d = dt / n as f32;
        let places = places_quilles();
        for _ in 0..n {
            if !*rigole {
                if self.boule.p.y > 650.0 && self.boule.p.y < 1480.0 {
                    self.boule.v.x += self.effet * 110.0 * d;
                }
                if self.boule.p.x.abs() > PISTE_X {
                    *rigole = true;
                    self.boule.v.x = 0.0;
                    self.boule.p.x = self.boule.p.x.signum() * (PISTE_X + 8.0);
                }
            }
            self.boule.p += self.boule.v * d;
            for q in self.quilles.iter_mut().filter(|q| q.actif) {
                q.p += q.v * d;
                freiner(&mut q.v, 260.0, 1.2, d);
            }
            if !*rigole {
                for q in self.quilles.iter_mut().filter(|q| q.actif) {
                    choc(&mut self.boule, q, 0.6);
                }
            }
            for i in 0..10 {
                for j in i + 1..10 {
                    let (a, b) = self.quilles.split_at_mut(j);
                    if a[i].actif && b[0].actif {
                        choc(&mut a[i], &mut b[0], 0.5);
                    }
                }
            }
            for (k, q) in self.quilles.iter_mut().enumerate() {
                if q.actif && ((q.p - places[k]).length() > 3.5 || q.v.length() > 25.0) {
                    self.tombees[k] = true;
                }
                if q.actif && (q.p.x.abs() > PISTE_X + 4.0 || q.p.y > PISTE_Y) {
                    q.actif = false;
                    self.tombees[k] = true;
                }
            }
        }
    }

    fn ui_bowling(&mut self, ui: &mut egui::Ui, dt: f32) {
        let (manche, essai, _, fini) = position_bowling(&self.lancers);
        let sc = scores_bowling(&self.lancers);
        // feuille de score
        ui.horizontal_wrapped(|ui| {
            let mut i = 0;
            for f in 0..10 {
                let mut txt = String::new();
                let n = if f < 9 { if self.lancers.get(i) == Some(&10) { 1 } else { 2 } } else { 3 };
                for k in 0..n {
                    if let Some(x) = self.lancers.get(i + k) {
                        let prec = if k > 0 { self.lancers.get(i + k - 1).copied() } else { None };
                        let s = if *x == 10 && (k == 0 || f == 9 && prec.map_or(true, |p| p == 10 || (k == 2 && self.lancers[i] + self.lancers[i + 1] == 10))) {
                            "X".to_string()
                        } else if k > 0 && prec.map_or(false, |p| p < 10 && p + x == 10) {
                            "/".into()
                        } else if *x == 0 {
                            "-".into()
                        } else {
                            x.to_string()
                        };
                        txt.push_str(&s);
                    }
                }
                if f < 9 {
                    i += n;
                }
                let total = sc.get(f).copied().flatten().map(|s| s.to_string()).unwrap_or_default();
                let texte = RichText::new(format!("{}│{:<3}│{:>3}", f + 1, txt, total)).monospace();
                ui.label(if f == manche && !fini { texte.color(OR) } else { texte });
            }
        });
        ui.horizontal(|ui| {
            ui.label("Effet :");
            crate::outil::curseur(ui, egui::Slider::new(&mut self.effet, -1.0..=1.0).show_value(false));
            ui.weak(if self.effet < -0.1 { "vers la gauche" } else if self.effet > 0.1 { "vers la droite" } else { "tout droit" });
            if ui.button("↺ Nouvelle partie").clicked() {
                self.lancers.clear();
                self.relever();
                self.eb = EtatBowling::Pret;
                self.boule = Corps::new(Vec2::new(0.0, 30.0), BOULE_R, 7.0);
            }
            if self.record > 0 {
                ui.label(RichText::new(format!("🏆 Record : {}", self.record)).color(OR));
            }
        });
        if fini {
            let s = sc.last().copied().flatten().unwrap_or(0);
            ui.label(RichText::new(format!("Partie finie : {s} points !{}", if s >= self.record { " 🏆" } else { "" })).size(20.0).color(OR));
        } else {
            ui.weak(format!("Manche {} · lancer {} · Appuie sur la piste là où tu veux partir, glisse vers le haut dans la direction voulue et relâche : plus tu glisses vite et loin, plus c'est fort.", manche + 1, essai + 1));
        }
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(260.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click_and_drag());
        // vue : y vers le haut, largeur exagérée pour bien voir
        let sy = r.rect.height() / (PISTE_Y + 60.0);
        let sx = (sy * 5.0).min(r.rect.width() / 160.0);
        let o = Pos2::new(r.rect.center().x, r.rect.bottom() - 20.0 * sy);
        let e = |q: Vec2| Pos2::new(o.x + q.x * sx, o.y - q.y * sy);
        match self.eb {
            EtatBowling::Pret if !fini => {
                if r.drag_started() {
                    self.appui = r.interact_pointer_pos();
                    if let Some(a) = self.appui {
                        self.boule.p = Vec2::new(((a.x - o.x) / sx).clamp(-44.0, 44.0), 30.0);
                    }
                }
                if let (Some(a), Some(b)) = (self.appui, r.interact_pointer_pos()) {
                    let d = b - a;
                    let ang = (d.x / (-d.y).max(30.0)).atan().clamp(-0.6, 0.6) * 0.12;
                    let force = ((-d.y).max(0.0) / 220.0).min(1.0);
                    for k in 0..30 {
                        let y = 30.0 + k as f32 * 50.0;
                        let x = self.boule.p.x + ang.tan() * (y - 30.0);
                        p.circle_filled(e(Vec2::new(x, y)), 1.5, Color32::from_white_alpha((40.0 + 160.0 * force) as u8));
                    }
                    if r.drag_stopped() {
                        self.appui = None;
                        if force > 0.08 {
                            let vit = 450.0 + 650.0 * force;
                            self.boule.v = Vec2::new(ang.sin(), ang.cos()) * vit;
                            self.avant = self.debout();
                            self.eb = EtatBowling::Roule { t: 0.0, rigole: false };
                        }
                    }
                } else if let Some(h) = r.hover_pos() {
                    self.boule.p = Vec2::new(((h.x - o.x) / sx).clamp(-44.0, 44.0), 30.0);
                }
            }
            EtatBowling::Roule { mut t, mut rigole } => {
                self.physique_bowling(dt, &mut rigole);
                t += dt;
                let calme = self.quilles.iter().all(|q| !q.actif || q.v.length() < 5.0);
                if (self.boule.p.y > PISTE_Y && calme) || t > 6.0 {
                    let tombe = self.avant.saturating_sub(self.debout()) as u32;
                    self.lancers.push(tombe);
                    self.eb = EtatBowling::Bilan(0.0);
                    let (_, _, _, fini) = position_bowling(&self.lancers);
                    if fini {
                        let s = scores_bowling(&self.lancers).last().copied().flatten().unwrap_or(0);
                        if s > self.record {
                            self.record = s;
                            enregistrer("bowling_record", &Some(s));
                        }
                    }
                } else {
                    self.eb = EtatBowling::Roule { t, rigole };
                }
            }
            EtatBowling::Bilan(t) => {
                let t = t + dt;
                self.eb = EtatBowling::Bilan(t);
                if t > 1.4 {
                    let (_, _, neuves, _) = position_bowling(&self.lancers);
                    if neuves {
                        self.relever();
                    } else {
                        for k in 0..10 {
                            if self.tombees[k] {
                                self.quilles[k].actif = false;
                            }
                        }
                    }
                    self.boule = Corps::new(Vec2::new(0.0, 30.0), BOULE_R, 7.0);
                    self.eb = EtatBowling::Pret;
                }
            }
            _ => {}
        }
        // dessin
        let fond = Rect::from_min_max(e(Vec2::new(-PISTE_X - 12.0, PISTE_Y)), e(Vec2::new(PISTE_X + 12.0, 0.0)));
        p.rect_filled(fond, 0.0, Color32::from_rgb(60, 60, 70));
        p.rect_filled(Rect::from_min_max(e(Vec2::new(-PISTE_X, PISTE_Y)), e(Vec2::new(PISTE_X, 0.0))), 0.0, Color32::from_rgb(220, 180, 120));
        for k in -3..=3 {
            let x = k as f32 * 13.0;
            p.add(Shape::convex_polygon(vec![e(Vec2::new(x, 470.0)), e(Vec2::new(x - 2.0, 440.0)), e(Vec2::new(x + 2.0, 440.0))], Color32::from_rgb(150, 90, 50), Stroke::NONE));
        }
        p.line_segment([e(Vec2::new(-PISTE_X, 0.0)), e(Vec2::new(PISTE_X, 0.0))], Stroke::new(2.0f32, Color32::RED));
        for (k, q) in self.quilles.iter().enumerate() {
            if !q.actif {
                continue;
            }
            let c = e(q.p);
            let coul = if self.tombees[k] { Color32::from_rgb(180, 180, 180) } else { Color32::WHITE };
            p.circle_filled(c, QUILLE_R * sx, coul);
            p.circle_stroke(c, QUILLE_R * sx * 0.5, Stroke::new(1.5f32, Color32::RED));
        }
        if !(matches!(self.eb, EtatBowling::Bilan(_)) || self.boule.p.y > PISTE_Y) {
            p.circle_filled(e(self.boule.p), BOULE_R * sx, Color32::from_rgb(40, 60, 160));
            p.circle_filled(e(self.boule.p) + Vec2::new(-3.0, -3.0), BOULE_R * sx * 0.2, Color32::from_white_alpha(120));
        }
        if let EtatBowling::Bilan(_) = self.eb {
            let x = *self.lancers.last().unwrap_or(&0);
            let mot = if x == 10 { "STRIKE ! 🎳".to_string() } else if self.debout() == 0 { "SPARE !".into() } else if x == 0 { "Raté…".into() } else { format!("{x} quille{}", if x > 1 { "s" } else { "" }) };
            p.text(r.rect.center(), Align2::CENTER_CENTER, mot, FontId::proportional(34.0), OR);
        }
    }

    // ---------------- pétanque ----------------

    fn nouvelle_mene(&mut self, qui: Equipe) {
        self.boules.clear();
        self.restantes = [3, 3];
        let p = Vec2::new(650.0 + alea() * 450.0, 140.0 + alea() * 220.0);
        self.cochonnet = Corps::new(p, 5.0, 0.3);
        self.ep = EtatPetanque::Lancer(qui);
    }

    /// Équipe qui tient le point (la boule la plus proche du cochonnet) et sa distance.
    pub fn point(&self) -> Option<(Equipe, f32)> {
        self.boules.iter().filter(|b| b.0.actif).map(|b| (b.1, (b.0.p - self.cochonnet.p).length())).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Points marqués à la fin d'une mène.
    pub fn compter(&self) -> Option<(Equipe, u32)> {
        let (eq, _) = self.point()?;
        let adverse = self.boules.iter().filter(|b| b.0.actif && b.1 != eq).map(|b| (b.0.p - self.cochonnet.p).length()).fold(f32::MAX, f32::min);
        let n = self.boules.iter().filter(|b| b.0.actif && b.1 == eq && (b.0.p - self.cochonnet.p).length() < adverse).count() as u32;
        Some((eq, n))
    }

    fn qui_joue(&self) -> Option<Equipe> {
        let [a, b] = self.restantes;
        if a == 0 && b == 0 {
            return None;
        }
        if a == 0 {
            return Some(Equipe::Ordi);
        }
        if b == 0 {
            return Some(Equipe::Toi);
        }
        match self.point() {
            None => Some(Equipe::Toi),
            Some((Equipe::Toi, _)) => Some(Equipe::Ordi),
            Some((Equipe::Ordi, _)) => Some(Equipe::Toi),
        }
    }

    fn lancer(&mut self, equipe: Equipe, cible: Vec2, tir: bool, precision: f32) {
        let dist = (cible - CERCLE).length();
        let err = Vec2::new(gauss(), gauss()) * precision * dist;
        let (vers, v) = if tir {
            let l = cible + err * 0.6;
            (l, (l - CERCLE).normalized() * 650.0)
        } else {
            let fin = cible + err;
            let l = CERCLE + (fin - CERCLE) * 0.8;
            let reste = (fin - l).length();
            (l, (fin - CERCLE).normalized() * (2.0 * 330.0 * reste).sqrt())
        };
        let k = if equipe == Equipe::Toi { 0 } else { 1 };
        self.restantes[k] -= 1;
        self.ep = EtatPetanque::Vol { de: CERCLE, vers, t: 0.0, v, equipe };
    }

    fn physique_petanque(&mut self, dt: f32) {
        let n = 10;
        let d = dt / n as f32;
        for _ in 0..n {
            for b in self.boules.iter_mut().filter(|b| b.0.actif) {
                b.0.p += b.0.v * d;
                freiner(&mut b.0.v, 330.0, 0.0, d);
            }
            self.cochonnet.p += self.cochonnet.v * d;
            freiner(&mut self.cochonnet.v, 330.0, 0.0, d);
            let k = self.boules.len();
            for i in 0..k {
                if !self.boules[i].0.actif {
                    continue;
                }
                choc(&mut self.boules[i].0, &mut self.cochonnet, 0.5);
                for j in i + 1..k {
                    if self.boules[j].0.actif {
                        let (a, b) = self.boules.split_at_mut(j);
                        choc(&mut a[i].0, &mut b[0].0, 0.4);
                    }
                }
            }
            for b in self.boules.iter_mut() {
                if b.0.p.x < 0.0 || b.0.p.x > TERRAIN_L || b.0.p.y < 0.0 || b.0.p.y > TERRAIN_H {
                    b.0.actif = false; // sortie : boule morte
                }
            }
        }
    }

    fn ui_petanque(&mut self, ui: &mut egui::Ui, dt: f32) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Toi {} – {} Ordi", self.points[0], self.points[1])).size(20.0).strong());
            ui.label(format!("· boules : toi {} · ordi {}", self.restantes[0], self.restantes[1]));
            ui.separator();
            ui.selectable_value(&mut self.mode_tir, false, "🎯 Pointer");
            ui.selectable_value(&mut self.mode_tir, true, "💥 Tirer");
            ui.separator();
            for (k, n) in ["Facile", "Moyen", "Fort"].iter().enumerate() {
                ui.selectable_value(&mut self.niveau, k, *n);
            }
            if ui.button("↺ Nouvelle partie").clicked() {
                self.points = [0, 0];
                self.nouvelle_mene(Equipe::Toi);
            }
        });
        ui.weak("Clique là où tu veux que ta boule s'arrête (pointer) ou sur une boule à chasser (tirer). La première équipe à 13 points gagne.");
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::click());
        let v = Vue::ajuster(r.rect.shrink(6.0), TERRAIN_L, TERRAIN_H);
        let mut ep = self.ep.clone();
        match &mut ep {
            EtatPetanque::Lancer(Equipe::Toi) => {
                if let Some(q) = r.interact_pointer_pos().filter(|_| r.clicked()) {
                    let c = v.m(q);
                    if c.x > CERCLE.x + 40.0 && c.x < TERRAIN_L && c.y > 0.0 && c.y < TERRAIN_H {
                        self.lancer(Equipe::Toi, c, self.mode_tir, 0.025);
                        ep = self.ep.clone();
                    }
                }
                if let Some(h) = r.hover_pos() {
                    p.circle_stroke(h, BOULE_P * v.s, Stroke::new(1.5f32, Color32::WHITE));
                }
            }
            EtatPetanque::Lancer(Equipe::Ordi) => {
                let t0 = *self.attente.get_or_insert_with(Instant::now);
                if t0.elapsed() > Duration::from_millis(900) {
                    self.attente = None;
                    let precision = [0.04, 0.027, 0.016][self.niveau];
                    let mienne = self.boules.iter().filter(|b| b.0.actif && b.1 == Equipe::Ordi).map(|b| (b.0.p - self.cochonnet.p).length()).fold(f32::MAX, f32::min);
                    let gene = self.boules.iter().filter(|b| b.0.actif && b.1 == Equipe::Toi).min_by(|a, b| (a.0.p - self.cochonnet.p).length().total_cmp(&(b.0.p - self.cochonnet.p).length())).map(|b| (b.0.p, (b.0.p - self.cochonnet.p).length()));
                    match gene {
                        Some((pos, d)) if d < 30.0 && mienne > 45.0 && self.niveau > 0 => self.lancer(Equipe::Ordi, pos, true, precision),
                        _ => self.lancer(Equipe::Ordi, self.cochonnet.p, false, precision),
                    }
                    ep = self.ep.clone();
                }
            }
            EtatPetanque::Vol { de, vers, t, v: vit, equipe } => {
                *t += dt / 0.9;
                if *t >= 1.0 {
                    let mut c = Corps::new(*vers, BOULE_P, 1.0);
                    c.v = *vit;
                    self.boules.push((c, *equipe));
                    ep = EtatPetanque::Roule;
                } else {
                    let pos = *de + (*vers - *de) * *t;
                    let haut = (*t * PI).sin();
                    p.circle_filled(v.e(pos) + Vec2::new(0.0, 4.0), BOULE_P * v.s, Color32::from_black_alpha(70));
                    let coul = if *equipe == Equipe::Toi { Color32::from_rgb(200, 205, 215) } else { Color32::from_rgb(150, 120, 90) };
                    p.circle_filled(v.e(pos) - Vec2::new(0.0, haut * 60.0 * v.s), BOULE_P * v.s * (1.0 + haut * 0.6), coul);
                }
            }
            EtatPetanque::Roule => {
                self.physique_petanque(dt);
                let calme = self.boules.iter().all(|b| !b.0.actif || b.0.v.length() < 1.0) && self.cochonnet.v.length() < 1.0;
                let dehors = self.cochonnet.p.x < 0.0 || self.cochonnet.p.x > TERRAIN_L || self.cochonnet.p.y < 0.0 || self.cochonnet.p.y > TERRAIN_H;
                if dehors {
                    ep = EtatPetanque::FinMene("Le cochonnet est sorti : mène nulle !".into(), 0.0);
                } else if calme {
                    ep = match self.qui_joue() {
                        Some(e) => EtatPetanque::Lancer(e),
                        None => {
                            let (eq, n) = self.compter().unwrap_or((Equipe::Toi, 0));
                            let k = if eq == Equipe::Toi { 0 } else { 1 };
                            self.points[k] += n;
                            if self.points[k] >= 13 {
                                EtatPetanque::Fin(if eq == Equipe::Toi { format!("Tu gagnes {} à {} ! 🎉", self.points[0], self.points[1]) } else { format!("L'ordi gagne {} à {}.", self.points[1], self.points[0]) })
                            } else {
                                EtatPetanque::FinMene(format!("{} marque {n} point{}.", if eq == Equipe::Toi { "Tu" } else { "L'ordi" }, if n > 1 { "s" } else { "" }), 0.0)
                            }
                        }
                    };
                }
            }
            EtatPetanque::FinMene(_, t) => {
                *t += dt;
                if *t > 2.5 {
                    let qui = match self.compter() {
                        Some((Equipe::Ordi, _)) => Equipe::Ordi,
                        _ => Equipe::Toi,
                    };
                    self.nouvelle_mene(qui);
                    ep = self.ep.clone();
                }
            }
            EtatPetanque::Fin(_) => {}
        }
        self.ep = ep;
        // dessin
        p.rect_filled(v.rect(&[0.0, 0.0, TERRAIN_L, TERRAIN_H]), 4.0, Color32::from_rgb(205, 180, 135));
        for k in 0..60 {
            let x = (k as f32 * 211.0) % TERRAIN_L;
            let y = (k as f32 * 97.0) % TERRAIN_H;
            p.circle_filled(v.e(Vec2::new(x, y)), 1.5 * v.s, Color32::from_rgb(170, 150, 110));
        }
        p.rect_stroke(v.rect(&[0.0, 0.0, TERRAIN_L, TERRAIN_H]), 4.0, Stroke::new(6.0 * v.s, Color32::from_rgb(120, 90, 60)), egui::StrokeKind::Outside);
        p.circle_stroke(v.e(CERCLE), 25.0 * v.s, Stroke::new(2.0f32, Color32::WHITE));
        p.circle_filled(v.e(self.cochonnet.p), 5.0 * v.s, Color32::from_rgb(240, 200, 60));
        let point = self.point();
        for (b, eq) in &self.boules {
            if !b.actif {
                continue;
            }
            let coul = if *eq == Equipe::Toi { Color32::from_rgb(200, 205, 215) } else { Color32::from_rgb(150, 120, 90) };
            p.circle_filled(v.e(b.p) + Vec2::new(1.5, 2.0), BOULE_P * v.s, Color32::from_black_alpha(70));
            p.circle_filled(v.e(b.p), BOULE_P * v.s, coul);
            for k in 0..3 {
                p.line_segment([v.e(b.p) + Vec2::new(-BOULE_P * 0.7, (k as f32 - 1.0) * 4.0) * v.s, v.e(b.p) + Vec2::new(BOULE_P * 0.7, (k as f32 - 1.0) * 4.0) * v.s], Stroke::new(1.0f32, Color32::from_black_alpha(60)));
            }
        }
        if let Some((eq, _)) = point {
            let txt = if eq == Equipe::Toi { "Tu tiens le point" } else { "L'ordi tient le point" };
            p.text(r.rect.left_top() + Vec2::new(12.0, 12.0), Align2::LEFT_TOP, txt, FontId::proportional(16.0), Color32::BLACK);
        }
        match &self.ep {
            EtatPetanque::FinMene(m, _) | EtatPetanque::Fin(m) => {
                p.text(r.rect.center(), Align2::CENTER_CENTER, m, FontId::proportional(28.0), Color32::BLACK);
            }
            EtatPetanque::Lancer(Equipe::Ordi) => {
                p.text(r.rect.center_top() + Vec2::new(0.0, 14.0), Align2::CENTER_TOP, "L'ordi se concentre…", FontId::proportional(16.0), Color32::BLACK);
            }
            _ => {}
        }
        let _ = &self.msg;
    }
}

impl Outil for Boulodrome {
    fn nom(&self) -> &'static str {
        "🎳 Bowling et pétanque"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.onglet, 0, RichText::new("🎳 Bowling").size(16.0));
            ui.selectable_value(&mut self.onglet, 1, RichText::new("⚪ Pétanque").size(16.0));
        });
        if self.onglet == 0 {
            self.ui_bowling(ui, dt);
        } else {
            self.ui_petanque(ui, dt);
        }
    }
}

// ===================================================================================================
// 💣 Bataille de chars
// ===================================================================================================

pub const CHAMP_L: usize = 1000;
pub const CHAMP_H: f32 = 520.0;
const GRAVITE: f32 = 300.0;
const ARMES: [(&str, f32, f32, u32); 3] = [("Obus", 32.0, 45.0, 99), ("Grosse bombe", 62.0, 70.0, 2), ("Triple", 24.0, 30.0, 3)];

#[derive(Clone, Debug)]
pub struct Char {
    pub x: f32,
    pub vie: f32,
    pub angle: f32,
    pub puissance: f32,
    pub munitions: [u32; 3],
    pub arme: usize,
}

#[derive(Clone, Debug)]
struct Obus {
    p: Vec2,
    v: Vec2,
    rayon: f32,
    degats: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum EtatChars {
    Viser,
    Vol,
    Fin(usize),
}

pub struct Chars {
    pub sol: Vec<f32>,
    pub chars: [Char; 2],
    pub tour: usize,
    pub vent: f32,
    obus: Vec<Obus>,
    explosions: Vec<(Vec2, f32, f32)>,
    etat: EtatChars,
    ordi: bool,
    niveau: usize,
    attente: Option<Instant>,
    dernier: Instant,
    victoires: u32,
}

pub fn terrain() -> Vec<f32> {
    let (a, b, c) = (alea() * 6.0, alea() * 6.0, alea() * 6.0);
    (0..=CHAMP_L)
        .map(|x| {
            let x = x as f32;
            150.0 + 60.0 * (x * 0.006 + a).sin() + 35.0 * (x * 0.017 + b).sin() + 12.0 * (x * 0.05 + c).sin() + 80.0 * (-((x - 500.0) / 160.0).powi(2)).exp()
        })
        .collect()
}

impl Char {
    fn new(x: f32, angle: f32) -> Self {
        Char { x, vie: 100.0, angle, puissance: 60.0, munitions: [99, ARMES[1].3, ARMES[2].3], arme: 0 }
    }
}

impl Chars {
    pub fn new() -> Self {
        let mut c = Chars { sol: terrain(), chars: [Char::new(120.0 + alea() * 100.0, 50.0), Char::new(780.0 + alea() * 100.0, 130.0)], tour: 0, vent: 0.0, obus: vec![], explosions: vec![], etat: EtatChars::Viser, ordi: true, niveau: 1, attente: None, dernier: Instant::now(), victoires: charger::<Option<u32>>("chars_victoires").unwrap_or(0) };
        c.changer_vent();
        c
    }

    fn changer_vent(&mut self) {
        self.vent = gauss() * 25.0;
    }

    pub fn hauteur(&self, x: f32) -> f32 {
        let i = (x.max(0.0) as usize).min(CHAMP_L);
        self.sol[i]
    }

    fn canon(&self, k: usize) -> Vec2 {
        let c = &self.chars[k];
        Vec2::new(c.x, self.hauteur(c.x) + 10.0)
    }

    fn vitesse(angle: f32, puissance: f32) -> Vec2 {
        let a = angle.to_radians();
        Vec2::new(a.cos(), a.sin()) * puissance * 7.0
    }

    /// Point d'impact d'un tir (sans compter les chars), pour l'ordi.
    pub fn impact(&self, depart: Vec2, mut v: Vec2) -> Vec2 {
        let mut p = depart;
        let d = 1.0 / 120.0;
        for _ in 0..2400 {
            v.y -= GRAVITE * d;
            v.x += self.vent * d;
            p += v * d;
            if p.x < 0.0 || p.x > CHAMP_L as f32 {
                return p;
            }
            if p.y <= self.hauteur(p.x) {
                return p;
            }
        }
        p
    }

    fn tirer(&mut self) {
        let k = self.tour;
        let c = self.chars[k].clone();
        let (_, rayon, degats, _) = ARMES[c.arme];
        let depart = self.canon(k) + Vitesse::dir(c.angle) * 14.0;
        let angles: &[f32] = if c.arme == 2 { &[-4.0, 0.0, 4.0] } else { &[0.0] };
        for da in angles {
            self.obus.push(Obus { p: depart, v: Chars::vitesse(c.angle + da, c.puissance), rayon, degats });
        }
        if c.arme > 0 {
            self.chars[k].munitions[c.arme] -= 1;
            if self.chars[k].munitions[c.arme] == 0 {
                self.chars[k].arme = 0;
            }
        }
        self.etat = EtatChars::Vol;
    }

    /// Creuse le terrain et abîme les chars proches.
    pub fn exploser(&mut self, p: Vec2, rayon: f32, degats: f32) {
        let x0 = (p.x - rayon).max(0.0) as usize;
        let x1 = ((p.x + rayon) as usize).min(CHAMP_L);
        for x in x0..=x1 {
            let dx = x as f32 - p.x;
            let dy = (rayon * rayon - dx * dx).max(0.0).sqrt();
            let h = self.sol[x];
            let dedans = h.clamp(p.y - dy, p.y + dy) - (p.y - dy);
            self.sol[x] = (h - dedans).max(5.0);
        }
        for k in 0..2 {
            let c = Vec2::new(self.chars[k].x, self.hauteur(self.chars[k].x) + 6.0);
            let d = (c - p).length();
            if d < rayon + 12.0 {
                self.chars[k].vie -= degats * (1.0 - d / (rayon + 12.0)).max(0.0) + 4.0;
            }
        }
        self.explosions.push((p, rayon, 0.0));
    }

    /// Le réglage de l'ordi : essaie beaucoup de tirs et garde le plus proche, avec une erreur selon le niveau.
    pub fn viser_ordi(&self, k: usize) -> (f32, f32) {
        let cible = self.chars[1 - k].x;
        let depart = self.canon(k);
        let gauche = cible < self.chars[k].x;
        let mut mieux = (90.0, 50.0, f32::MAX);
        let mut a = 15.0;
        while a <= 80.0 {
            let angle = if gauche { 180.0 - a } else { a };
            let mut pw = 15.0;
            while pw <= 100.0 {
                let i = self.impact(depart + Vitesse::dir(angle) * 14.0, Chars::vitesse(angle, pw));
                let e = (i.x - cible).abs();
                if e < mieux.2 {
                    mieux = (angle, pw, e);
                }
                pw += 1.0;
            }
            a += 2.5;
        }
        let err = [6.0, 3.0, 1.2][self.niveau];
        (mieux.0 + gauss() * err * 0.6, (mieux.1 + gauss() * err).clamp(5.0, 100.0))
    }
}

/// Petite aide : vecteur unité dans la direction d'un angle en degrés (0 = droite, 90 = haut).
struct Vitesse;
impl Vitesse {
    fn dir(angle: f32) -> Vec2 {
        let a = angle.to_radians();
        Vec2::new(a.cos(), a.sin())
    }
}

impl Outil for Chars {
    fn nom(&self) -> &'static str {
        "💣 Bataille de chars"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        let joueur = |s: &Chars, k: usize| if s.ordi { if k == 0 { "Toi".to_string() } else { "L'ordi".to_string() } } else { format!("Joueur {}", k + 1) };
        ui.horizontal_wrapped(|ui| {
            let mut neuf = false;
            if ui.selectable_label(self.ordi, "🤖 Contre l'ordi").clicked() && !self.ordi {
                self.ordi = true;
                neuf = true;
            }
            if ui.selectable_label(!self.ordi, "👥 À deux").clicked() && self.ordi {
                self.ordi = false;
                neuf = true;
            }
            if self.ordi {
                for (k, n) in ["Facile", "Moyen", "Fort"].iter().enumerate() {
                    ui.selectable_value(&mut self.niveau, k, *n);
                }
            }
            if ui.button("↺ Nouvelle partie").clicked() {
                neuf = true;
            }
            if neuf {
                let (o, n, v) = (self.ordi, self.niveau, self.victoires);
                *self = Chars::new();
                self.ordi = o;
                self.niveau = n;
                self.victoires = v;
            }
            if self.ordi {
                ui.label(RichText::new(format!("🏆 {} victoire(s)", self.victoires)).color(OR));
            }
        });
        let k = self.tour;
        let humain = !(self.ordi && k == 1);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{} joue", joueur(self, k))).strong().color(if k == 0 { Color32::from_rgb(120, 180, 255) } else { Color32::from_rgb(255, 140, 120) }));
            ui.label(format!("· vent {} {:.0}", if self.vent < 0.0 { "←" } else { "→" }, self.vent.abs()));
            if humain && self.etat == EtatChars::Viser {
                let c = &mut self.chars[k];
                ui.label("Angle");
                ui.add(egui::DragValue::new(&mut c.angle).range(0.0..=180.0).speed(0.5).suffix("°"));
                ui.label("Force");
                ui.add(egui::DragValue::new(&mut c.puissance).range(5.0..=100.0).speed(0.5));
                for (a, (nom, _, _, _)) in ARMES.iter().enumerate() {
                    let txt = if a == 0 { nom.to_string() } else { format!("{nom} ×{}", c.munitions[a]) };
                    if ui.add_enabled(c.munitions[a] > 0, egui::SelectableLabel::new(c.arme == a, txt)).clicked() {
                        c.arme = a;
                    }
                }
                if ui.button(RichText::new("🔥 Feu !").strong()).clicked() {
                    self.tirer();
                }
            }
        });
        ui.weak("← → pour l'angle, ↑ ↓ pour la force, Espace pour tirer. Le vent pousse les obus, les explosions creusent le terrain.");
        if humain && self.etat == EtatChars::Viser {
            let (g, d, h, b, feu) = ui.input(|i| (i.key_down(Key::ArrowLeft), i.key_down(Key::ArrowRight), i.key_down(Key::ArrowUp), i.key_down(Key::ArrowDown), i.key_pressed(Key::Space)));
            let c = &mut self.chars[k];
            c.angle = (c.angle + (g as i32 - d as i32) as f32 * 40.0 * dt).clamp(0.0, 180.0);
            c.puissance = (c.puissance + (h as i32 - b as i32) as f32 * 25.0 * dt).clamp(5.0, 100.0);
            if feu {
                self.tirer();
            }
        }
        // ordi
        if !humain && self.etat == EtatChars::Viser {
            let t0 = *self.attente.get_or_insert_with(Instant::now);
            if t0.elapsed() > Duration::from_millis(1000) {
                self.attente = None;
                let (a, pw) = self.viser_ordi(1);
                let c = &mut self.chars[1];
                c.angle = a;
                c.puissance = pw;
                c.arme = if c.munitions[1] > 0 && c.vie < 60.0 { 1 } else if c.munitions[2] > 0 && alea() < 0.3 { 2 } else { 0 };
                self.tirer();
            }
        }
        // vol des obus
        if self.etat == EtatChars::Vol {
            let n = 8;
            let d = dt / n as f32;
            for _ in 0..n {
                let mut boum = vec![];
                for (i, o) in self.obus.iter_mut().enumerate() {
                    o.v.y -= GRAVITE * d;
                    o.v.x += self.vent * d;
                    o.p += o.v * d;
                    let _ = i;
                }
                for (i, o) in self.obus.iter().enumerate() {
                    let touche_char = (0..2).any(|c| (Vec2::new(self.chars[c].x, self.hauteur(self.chars[c].x) + 6.0) - o.p).length() < 12.0);
                    if o.p.x < -50.0 || o.p.x > CHAMP_L as f32 + 50.0 || o.p.y < 0.0 {
                        boum.push((i, None));
                    } else if touche_char || (o.p.x >= 0.0 && o.p.x <= CHAMP_L as f32 && o.p.y <= self.hauteur(o.p.x)) {
                        boum.push((i, Some((o.p, o.rayon, o.degats))));
                    }
                }
                for (i, e) in boum.iter().rev() {
                    self.obus.remove(*i);
                    if let Some((p, r, dg)) = e {
                        self.exploser(*p, *r, *dg);
                    }
                }
            }
            if self.obus.is_empty() {
                let morts: Vec<usize> = (0..2).filter(|c| self.chars[*c].vie <= 0.0).collect();
                if !morts.is_empty() {
                    let g = if morts.len() == 2 { self.tour } else { 1 - morts[0] };
                    self.etat = EtatChars::Fin(g);
                    if self.ordi && g == 0 {
                        self.victoires += 1;
                        enregistrer("chars_victoires", &Some(self.victoires));
                    }
                } else {
                    self.tour = 1 - self.tour;
                    self.changer_vent();
                    self.etat = EtatChars::Viser;
                }
            }
        }
        for e in self.explosions.iter_mut() {
            e.2 += dt;
        }
        self.explosions.retain(|e| e.2 < 0.6);
        // dessin
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(240.0));
        let (r, p) = ui.allocate_painter(taille, Sense::hover());
        let s = (r.rect.width() / CHAMP_L as f32).min(r.rect.height() / CHAMP_H);
        let o = Pos2::new(r.rect.center().x - CHAMP_L as f32 * s / 2.0, r.rect.center().y + CHAMP_H * s / 2.0);
        let e = |q: Vec2| Pos2::new(o.x + q.x * s, o.y - q.y * s);
        let ciel = Rect::from_min_max(e(Vec2::new(0.0, CHAMP_H)), e(Vec2::new(CHAMP_L as f32, 0.0)));
        p.rect_filled(ciel, 0.0, Color32::from_rgb(140, 190, 235));
        p.circle_filled(e(Vec2::new(850.0, 460.0)), 26.0 * s, Color32::from_rgb(255, 230, 140));
        let mut x = 0;
        while x < CHAMP_L {
            let x2 = (x + 4).min(CHAMP_L);
            let h = self.sol[x].max(self.sol[x2]);
            p.rect_filled(Rect::from_min_max(e(Vec2::new(x as f32, h)), e(Vec2::new(x2 as f32 + 0.5, 0.0))), 0.0, Color32::from_rgb(110, 85, 55));
            p.rect_filled(Rect::from_min_max(e(Vec2::new(x as f32, h)), e(Vec2::new(x2 as f32 + 0.5, h - 6.0))), 0.0, Color32::from_rgb(90, 160, 70));
            x = x2;
        }
        for c in 0..2 {
            let ch = &self.chars[c];
            if ch.vie <= 0.0 {
                continue;
            }
            let base = Vec2::new(ch.x, self.hauteur(ch.x));
            let coul = if c == 0 { Color32::from_rgb(60, 110, 200) } else { Color32::from_rgb(200, 70, 60) };
            p.rect_filled(Rect::from_min_max(e(base + Vec2::new(-14.0, 9.0)), e(base + Vec2::new(14.0, 0.0))), 3.0, coul);
            p.circle_filled(e(base + Vec2::new(0.0, 10.0)), 7.0 * s, coul);
            let bout = base + Vec2::new(0.0, 10.0) + Vitesse::dir(ch.angle) * 16.0;
            p.line_segment([e(base + Vec2::new(0.0, 10.0)), e(bout)], Stroke::new(3.5 * s, Color32::from_rgb(40, 40, 40)));
            let barre = Rect::from_min_size(e(base + Vec2::new(-18.0, 34.0)), Vec2::new(36.0 * s, 5.0));
            p.rect_filled(barre, 2.0, Color32::from_black_alpha(120));
            p.rect_filled(Rect::from_min_size(barre.min, Vec2::new(36.0 * s * (ch.vie / 100.0).max(0.0), 5.0)), 2.0, if ch.vie > 40.0 { VERT } else { Color32::RED });
            if c == self.tour && self.etat == EtatChars::Viser {
                p.text(e(base + Vec2::new(0.0, 52.0)), Align2::CENTER_CENTER, format!("{:.0}° · {:.0}", ch.angle, ch.puissance), FontId::proportional(13.0), Color32::BLACK);
            }
        }
        for ob in &self.obus {
            p.circle_filled(e(ob.p), 3.5, Color32::BLACK);
        }
        for (c, rr, t) in &self.explosions {
            let f = t / 0.6;
            p.circle_filled(e(*c), rr * s * (0.5 + f), Color32::from_rgba_unmultiplied(255, (200.0 - 150.0 * f) as u8, 40, (220.0 * (1.0 - f)) as u8));
        }
        // flèche du vent
        let w = e(Vec2::new(500.0, 495.0));
        p.arrow(w, Vec2::new(self.vent * 1.5 * s, 0.0), Stroke::new(2.0f32, Color32::WHITE));
        if let EtatChars::Fin(g) = self.etat {
            p.text(r.rect.center(), Align2::CENTER_CENTER, format!("{} gagne{} ! 🎉", joueur(self, g), if self.ordi && g == 0 { "s" } else { "" }), FontId::proportional(34.0), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chocs() {
        let mut a = Corps::new(Vec2::new(0.0, 0.0), 10.0, 1.0);
        let mut b = Corps::new(Vec2::new(19.0, 0.0), 10.0, 1.0);
        a.v = Vec2::new(100.0, 0.0);
        assert!(choc(&mut a, &mut b, 1.0));
        assert!(a.v.x.abs() < 1e-3 && (b.v.x - 100.0).abs() < 1e-3, "{a:?} {b:?}");
        let mut c = Corps::new(Vec2::new(5.0, 5.0), 8.0, 1.0);
        c.v = Vec2::new(0.0, -50.0);
        assert!(rebond(&mut c, Vec2::new(-100.0, 0.0), Vec2::new(100.0, 0.0), 1.0));
        assert!(c.v.y > 0.0 && c.p.y >= 8.0 - 1e-3);
    }

    #[test]
    fn golf_jouable() {
        for (k, tr) in parcours_classique().iter().enumerate() {
            let d = v2(tr.depart);
            let t = v2(tr.trou);
            assert!(!tr.eau.iter().any(|r| dans(r, d) || dans(r, t)), "trou {k}");
            assert!(tr.murs.iter().all(|m| distance_segment(t, Vec2::new(m[0], m[1]), Vec2::new(m[2], m[3])) > TROU_R + 4.0), "trou {k}");
        }
        // trou 1 : un tir droit et doux finit dedans
        let tr = &parcours_classique()[0];
        let mut b = Corps::new(v2(tr.depart), BALLE_R, 1.0);
        b.v = Vec2::new(500.0, 0.0);
        let mut ev = Evenement::Rien;
        for _ in 0..600 {
            ev = rouler(&mut b, tr, 1.0 / 60.0);
            if ev != Evenement::Rien || b.v.length() < 1.0 {
                break;
            }
        }
        assert!(b.p.x > 400.0, "la balle a avancé : {b:?} {ev:?}");
        // l'eau est détectée
        let tr = &parcours_classique()[4];
        let mut b = Corps::new(Vec2::new(500.0, 100.0), BALLE_R, 1.0);
        assert_eq!(rouler(&mut b, tr, 0.01), Evenement::Eau);
    }

    #[test]
    fn billard() {
        let mut bi = Billard::new();
        assert_eq!(bi.billes.len(), 16);
        for i in 0..16 {
            for j in i + 1..16 {
                assert!((bi.billes[i].p - bi.billes[j].p).length() >= BILLE_R * 2.0 - 0.01);
            }
        }
        // casse : tout finit par s'arrêter
        bi.billes[0].v = Vec2::new(1400.0, 3.0);
        let (mut pr, mut em) = (None, vec![]);
        for _ in 0..3000 {
            bi.physique(1.0 / 60.0, &mut pr, &mut em);
            if bi.arrete() {
                break;
            }
        }
        assert!(bi.arrete());
        assert!(pr.is_some());
        assert!(bi.billes.iter().filter(|b| b.actif).all(|b| b.p.x >= 0.0 && b.p.x <= TABLE_L && b.p.y >= 0.0 && b.p.y <= TABLE_H));
        // règles
        let mut bi = Billard::new();
        bi.billes[3].actif = false;
        bi.arbitrer(Some(3), &[3]);
        assert_eq!(bi.groupes, [Some(true), Some(false)]);
        assert_eq!(bi.tour, 0, "on rejoue après avoir empoché");
        bi.arbitrer(Some(10), &[]);
        assert_eq!(bi.tour, 1, "toucher une bille de l'autre groupe = faute");
        assert_eq!(bi.etat, EtatBillard::PlaceBlanche);
        let mut bi = Billard::new();
        bi.groupes = [Some(true), Some(false)];
        bi.billes[8].actif = false;
        bi.arbitrer(Some(8), &[8]);
        assert_eq!(bi.etat, EtatBillard::Fin(1), "noire trop tôt : on perd");
        // l'ordi trouve un coup facile
        let mut bi = Billard::new();
        for b in bi.billes.iter_mut().skip(1) {
            b.actif = false;
        }
        bi.billes[0].p = Vec2::new(500.0, 250.0);
        bi.billes[1] = Corps::new(Vec2::new(800.0, 250.0), BILLE_R, 1.0);
        bi.billes[8] = Corps::new(Vec2::new(300.0, 100.0), BILLE_R, 1.0);
        bi.tour = 1;
        bi.groupes = [Some(false), Some(true)];
        let (dir, v, note) = bi.meilleur_coup();
        assert!(note > 0.0 && v > 100.0 && dir.x > 0.0);
    }

    #[test]
    fn bowling_scores() {
        assert_eq!(scores_bowling(&[10; 12]).last().copied().flatten(), Some(300));
        assert_eq!(scores_bowling(&[9, 0].repeat(10)).last().copied().flatten(), Some(90));
        let spares: Vec<u32> = [5, 5].repeat(10).into_iter().chain([5]).collect();
        assert_eq!(scores_bowling(&spares).last().copied().flatten(), Some(150));
        assert_eq!(scores_bowling(&[10, 3, 4]), vec![Some(17), Some(24)]);
        assert_eq!(scores_bowling(&[10, 3]), vec![None, None]);
        assert_eq!(position_bowling(&[]), (0, 0, true, false));
        assert_eq!(position_bowling(&[10]), (1, 0, true, false));
        assert_eq!(position_bowling(&[3]), (0, 1, false, false));
        assert_eq!(position_bowling(&[10; 9]), (9, 0, true, false));
        assert_eq!(position_bowling(&[10; 11]), (9, 2, true, false));
        assert_eq!(position_bowling(&[10; 12]).3, true);
        let mut l = vec![0; 18];
        l.extend([3, 4]);
        assert_eq!(position_bowling(&l).3, true);
        l.truncate(18);
        l.extend([7, 3]);
        assert_eq!(position_bowling(&l), (9, 2, true, false));
    }

    #[test]
    fn bowling_physique() {
        let mut b = Boulodrome::new();
        b.boule.v = Vec2::new(0.0, 900.0);
        let mut rig = false;
        for _ in 0..300 {
            b.physique_bowling(1.0 / 60.0, &mut rig);
        }
        assert!(!rig);
        assert!(b.debout() <= 6, "une boule au centre renverse plusieurs quilles ({})", b.debout());
        let mut b = Boulodrome::new();
        b.boule.p.x = 45.0;
        b.boule.v = Vec2::new(60.0, 900.0);
        let mut rig = false;
        for _ in 0..300 {
            b.physique_bowling(1.0 / 60.0, &mut rig);
        }
        assert!(rig, "dans la rigole");
        assert_eq!(b.debout(), 10);
    }

    #[test]
    fn petanque() {
        let mut b = Boulodrome::new();
        b.cochonnet.p = Vec2::new(800.0, 250.0);
        b.boules = vec![(Corps::new(Vec2::new(810.0, 250.0), BOULE_P, 1.0), Equipe::Toi), (Corps::new(Vec2::new(830.0, 250.0), BOULE_P, 1.0), Equipe::Ordi), (Corps::new(Vec2::new(800.0, 270.0), BOULE_P, 1.0), Equipe::Toi)];
        assert_eq!(b.compter(), Some((Equipe::Toi, 2)));
        b.restantes = [2, 2];
        assert_eq!(b.qui_joue(), Some(Equipe::Ordi));
        b.restantes = [2, 0];
        assert_eq!(b.qui_joue(), Some(Equipe::Toi));
    }

    #[test]
    fn chars() {
        let mut c = Chars::new();
        assert_eq!(c.sol.len(), CHAMP_L + 1);
        let avant = c.hauteur(500.0);
        c.exploser(Vec2::new(500.0, avant), 30.0, 40.0);
        assert!(c.hauteur(500.0) < avant - 20.0);
        // l'ordi fort tombe le plus souvent près de sa cible (terrain et erreur au hasard)
        let mut pres = 0;
        for _ in 0..10 {
            let mut c = Chars::new();
            c.niveau = 2;
            c.vent = 10.0;
            let (a, pw) = c.viser_ordi(1);
            let i = c.impact(c.canon(1) + Vitesse::dir(a) * 14.0, Chars::vitesse(a, pw));
            pres += ((i.x - c.chars[0].x).abs() < 120.0) as u32;
        }
        assert!(pres >= 7, "{pres}/10 tirs près de la cible");
    }
}
