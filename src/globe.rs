//! 🌍 Petit globe : une planète miniature à modeler. Tu montes les terres et creuses les mers au pinceau,
//! tu poses des villes, et les saisons, le jour et la nuit tournent tout seuls.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

const LON: usize = 128;
const LAT: usize = 64;
const RES: usize = 220;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Monde {
    /// Altitude de -1 (fond des mers) à 1 (sommets), 0 = niveau de la mer.
    alt: Vec<f32>,
    /// Villes (longitude, latitude en radians, nom).
    villes: Vec<(f32, f32, String)>,
    nom: String,
}

impl Default for Monde {
    fn default() -> Self {
        let mut m = Monde { alt: vec![-0.3; LON * LAT], villes: vec![], nom: "Ma planète".into() };
        m.continents(4);
        m
    }
}

impl Monde {
    fn i(lo: usize, la: usize) -> usize {
        la * LON + lo % LON
    }

    /// Altitude au point (lon, lat), interpolée.
    fn altitude(&self, lon: f32, lat: f32) -> f32 {
        let x = (lon / (2.0 * PI)).rem_euclid(1.0) * LON as f32;
        let y = ((lat + PI / 2.0) / PI * LAT as f32 - 0.5).clamp(0.0, (LAT - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let y1 = (y0 + 1).min(LAT - 1);
        let a = |lo: usize, la: usize| self.alt[Self::i(lo, la)];
        let h0 = a(x0, y0) * (1.0 - fx) + a(x0 + 1, y0) * fx;
        let h1 = a(x0, y1) * (1.0 - fx) + a(x0 + 1, y1) * fx;
        h0 * (1.0 - fy) + h1 * fy
    }

    /// Ajoute `force` autour du point (lon, lat), en douceur.
    fn pinceau(&mut self, lon: f32, lat: f32, rayon: f32, force: f32) {
        let centre = vers3d(lon, lat);
        for la in 0..LAT {
            for lo in 0..LON {
                let (plo, pla) = (lo as f32 / LON as f32 * 2.0 * PI, (la as f32 + 0.5) / LAT as f32 * PI - PI / 2.0);
                let p = vers3d(plo, pla);
                let d = ((p[0] - centre[0]).powi(2) + (p[1] - centre[1]).powi(2) + (p[2] - centre[2]).powi(2)).sqrt();
                if d < rayon {
                    let k = 1.0 - d / rayon;
                    let a = &mut self.alt[Self::i(lo, la)];
                    *a = (*a + force * k * k).clamp(-1.0, 1.0);
                }
            }
        }
    }

    fn continents(&mut self, n: usize) {
        self.alt = vec![-0.3; LON * LAT];
        self.villes.clear();
        for _ in 0..n {
            let (mut lon, mut lat) = (hasard(628) as f32 / 100.0, (hasard(200) as f32 / 100.0 - 1.0) * 0.8);
            for _ in 0..40 {
                self.pinceau(lon, lat, 0.3 + hasard(25) as f32 / 100.0, 0.09);
                lon += (hasard(100) as f32 / 100.0 - 0.5) * 0.35;
                lat = (lat + (hasard(100) as f32 / 100.0 - 0.5) * 0.25).clamp(-1.0, 1.0);
            }
        }
    }
}

fn vers3d(lon: f32, lat: f32) -> [f32; 3] {
    [lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos()]
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Tourner,
    Monter,
    Creuser,
    Ville,
}

pub struct Globe {
    m: Monde,
    rot: f32,
    incl: f32,
    jour: f32,
    tourne: bool,
    vitesse: f32,
    mode: Mode,
    taille_pinceau: f32,
    tex: Option<egui::TextureHandle>,
    sale: bool,
    modifie: bool,
}

const NOMS: [&str; 16] = ["Bourg-Joli", "Port-Écume", "Mont-Clair", "Lunaville", "Sablon", "Brumes", "Cap-Rose", "Vallonne", "Neigeville", "Corail", "Pic-Vert", "Ventôse", "Ombrelune", "Granit", "Perle", "Hautes-Herbes"];

impl Globe {
    pub fn new() -> Self {
        Globe { m: charger("globe"), rot: 0.0, incl: 0.35, jour: 0.0, tourne: true, vitesse: 1.0, mode: Mode::Tourner, taille_pinceau: 0.25, tex: None, sale: true, modifie: false }
    }

    /// Saison de -1 (hiver au nord) à 1 (été au nord), sur un cycle d'une minute et demie.
    fn saison(&self) -> f32 {
        (self.jour / 90.0 * 2.0 * PI).sin()
    }

    fn couleur(&self, lon: f32, lat: f32, lum: f32) -> [u8; 3] {
        let h = self.m.altitude(lon, lat);
        let s = self.saison();
        // calotte de glace qui grandit en hiver de chaque côté
        let froid = lat.abs() / (PI / 2.0) + h.max(0.0) * 0.6 - if lat > 0.0 { s } else { -s } * 0.12;
        let mut c: [f32; 3] = if h < -0.25 {
            [20.0, 50.0, 120.0]
        } else if h < 0.0 {
            [40.0, 110.0, 180.0]
        } else if h < 0.05 {
            [225.0, 205.0, 140.0]
        } else if h < 0.45 {
            // herbe : verte en été, rousse en automne (selon l'hémisphère)
            let ete = if lat > 0.0 { s } else { -s };
            let k = (ete + 1.0) / 2.0;
            [90.0 + (1.0 - k) * 110.0, 160.0 - (1.0 - k) * 50.0, 60.0]
        } else if h < 0.75 {
            [130.0, 110.0, 90.0]
        } else {
            [240.0, 240.0, 245.0]
        };
        if froid > 0.82 && h > -0.25 || froid > 0.9 {
            c = [235.0, 242.0, 250.0];
        }
        [(c[0] * lum) as u8, (c[1] * lum) as u8, (c[2] * lum) as u8]
    }

    /// Point de l'écran → (lon, lat) sur le globe, ou None hors du disque.
    fn sous(&self, u: f32, v: f32) -> Option<(f32, f32)> {
        let r2 = u * u + v * v;
        if r2 > 1.0 {
            return None;
        }
        let z = (1.0 - r2).sqrt();
        // inclinaison de la caméra (autour de x) puis rotation (autour de y)
        let (ci, si) = (self.incl.cos(), self.incl.sin());
        let (y, z) = (-v * ci + z * si, v * si + z * ci);
        let lat = y.clamp(-1.0, 1.0).asin();
        let lon = u.atan2(z) + self.rot;
        Some((lon, lat))
    }

    fn dessiner(&mut self, ctx: &egui::Context) {
        let soleil_lon = self.jour * 2.0 * PI / 20.0; // une journée = 20 s
        let soleil_lat = self.saison() * 0.41;
        let sol = vers3d(soleil_lon, soleil_lat);
        let mut px = vec![Color32::TRANSPARENT; RES * RES];
        for j in 0..RES {
            for i in 0..RES {
                let (u, v) = ((i as f32 + 0.5) / RES as f32 * 2.0 - 1.0, (j as f32 + 0.5) / RES as f32 * 2.0 - 1.0);
                let Some((lon, lat)) = self.sous(u, v) else { continue };
                let p = vers3d(lon, lat);
                let ecl = p[0] * sol[0] + p[1] * sol[1] + p[2] * sol[2];
                let lum = (ecl * 1.6 + 0.35).clamp(0.18, 1.0);
                let [r, g, b] = self.couleur(lon, lat, lum);
                px[j * RES + i] = Color32::from_rgb(r, g, b);
            }
        }
        let img = egui::ColorImage { size: [RES, RES], pixels: px };
        match &mut self.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("globe", img, egui::TextureOptions::LINEAR)),
        }
        self.sale = false;
    }
}

impl Outil for Globe {
    fn nom(&self) -> &'static str {
        "🌍 Petit globe"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        if self.tourne {
            self.rot += dt * 0.25 * self.vitesse;
            self.jour += dt * self.vitesse;
            self.sale = true;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.m.nom).desired_width(150.0).font(egui::TextStyle::Heading));
            for (m, t) in [(Mode::Tourner, "✋ Tourner"), (Mode::Monter, "⛰ Monter"), (Mode::Creuser, "🌊 Creuser"), (Mode::Ville, "🏠 Ville")] {
                if ui.selectable_label(self.mode == m, RichText::new(t).size(15.0)).clicked() {
                    self.mode = m;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let t = if self.tourne { "⏸ Pause" } else { "▶ Tourner" };
            ui.toggle_value(&mut self.tourne, t);
            ui.label("Vitesse");
            crate::outil::curseur(ui, egui::Slider::new(&mut self.vitesse, 0.1..=5.0).show_value(false));
            ui.label("Pinceau");
            crate::outil::curseur(ui, egui::Slider::new(&mut self.taille_pinceau, 0.1..=0.6).show_value(false));
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("🎲 Nouvelle planète").clicked() {
                self.m.continents(2 + hasard(5) as usize);
                self.sale = true;
                self.modifie = true;
            }
            if ui.button("🌊 Tout sous l'eau").clicked() {
                self.m.alt = vec![-0.4; LON * LAT];
                self.m.villes.clear();
                self.sale = true;
                self.modifie = true;
            }
            let s = self.saison();
            let saison = if s > 0.5 { "☀ été au nord" } else if s < -0.5 { "❄ hiver au nord" } else if (self.jour / 90.0).rem_euclid(1.0) < 0.5 { "🌸 printemps" } else { "🍂 automne" };
            ui.weak(format!("{saison} · {} villes", self.m.villes.len()));
        });
        let cote = ui.available_width().min(ui.available_height() - 10.0).clamp(200.0, 560.0);
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(cote), egui::Sense::click_and_drag());
        let p = ui.painter_at(rect);
        // étoiles
        for k in 0..40u32 {
            let x = rect.left() + ((k * 7919) % 997) as f32 / 997.0 * rect.width();
            let y = rect.top() + ((k * 104729) % 991) as f32 / 991.0 * rect.height();
            p.circle_filled(egui::pos2(x, y), 1.0, Color32::from_gray(160));
        }
        let rayon = cote * 0.46;
        let centre = rect.center();
        if let Some(pos) = r.interact_pointer_pos() {
            let (u, v) = ((pos.x - centre.x) / rayon, (pos.y - centre.y) / rayon);
            match self.mode {
                Mode::Tourner => {
                    let d = r.drag_delta();
                    self.rot -= d.x / rayon;
                    self.incl = (self.incl + d.y / rayon).clamp(-1.4, 1.4);
                    self.sale = true;
                }
                Mode::Monter | Mode::Creuser => {
                    if let Some((lon, lat)) = self.sous(u, v) {
                        let f = if self.mode == Mode::Monter { 0.05 } else { -0.05 };
                        self.m.pinceau(lon, lat, self.taille_pinceau, f);
                        self.sale = true;
                        self.modifie = true;
                    }
                }
                Mode::Ville => {
                    if r.clicked() {
                        if let Some((lon, lat)) = self.sous(u, v) {
                            if self.m.altitude(lon, lat) > 0.0 {
                                let n = NOMS[self.m.villes.len() % NOMS.len()];
                                self.m.villes.push((lon, lat, n.into()));
                                self.modifie = true;
                            }
                        }
                    }
                }
            }
        }
        if self.modifie && !r.dragged() {
            enregistrer("globe", &self.m);
            self.modifie = false;
        }
        if self.sale || self.tex.is_none() {
            self.dessiner(ui.ctx());
        }
        // halo d'atmosphère
        p.circle_filled(centre, rayon * 1.04, Color32::from_rgba_unmultiplied(90, 160, 255, 40));
        if let Some(t) = &self.tex {
            p.image(t.id(), egui::Rect::from_center_size(centre, Vec2::splat(rayon * 2.0)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        // villes visibles (côté face à nous), lumières la nuit
        let soleil = vers3d(self.jour * 2.0 * PI / 20.0, self.saison() * 0.41);
        let (ci, si) = (self.incl.cos(), self.incl.sin());
        for (lon, lat, n) in &self.m.villes {
            let l = lon - self.rot;
            let (x, y0, z0) = (lat.cos() * l.sin(), lat.sin(), lat.cos() * l.cos());
            // inverse de l'inclinaison
            let z = y0 * si + z0 * ci;
            let v = -(y0 * ci - z0 * si);
            if z <= 0.05 {
                continue;
            }
            let pt = centre + Vec2::new(x, v) * rayon;
            let q = vers3d(*lon, *lat);
            let nuit = q[0] * soleil[0] + q[1] * soleil[1] + q[2] * soleil[2] < 0.0;
            let c = if nuit { Color32::from_rgb(255, 220, 120) } else { Color32::from_rgb(200, 60, 60) };
            p.circle_filled(pt, if nuit { 3.5 } else { 2.5 }, c);
            if !nuit && cote > 300.0 {
                p.text(pt + Vec2::new(5.0, -5.0), egui::Align2::LEFT_BOTTOM, n, egui::FontId::proportional(11.0), Color32::WHITE);
            }
        }
        if self.tourne {
            ui.ctx().request_repaint();
        }
    }
}
