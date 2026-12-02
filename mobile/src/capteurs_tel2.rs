//! Téléphone et capteurs, suite : niveau de cadre et rapporteur (93, 94), boussole vers un lieu (97),
//! altimètre (98), dé et balle magique à secouer (113, 114), badges NFC (122, 123).
use crate::android::{self, Capteurs};
use crate::commun::*;
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// Les capteurs s'arrêtent quand l'outil n'est plus à l'écran (pour la batterie).
struct Vu(Instant);

impl Vu {
    fn cache(&self) -> bool {
        self.0.elapsed() > Duration::from_millis(800)
    }
}

/// Angle de la gravité dans le plan de l'écran : 0° téléphone debout, 90° couché sur le côté.
fn roulis(acc: [f32; 3]) -> f32 {
    acc[0].atan2(acc[1]).to_degrees()
}

fn normaliser(a: f32) -> f32 {
    (a + 540.0).rem_euclid(360.0) - 180.0
}

// ---------------------------------------------------------------------------------------------------
// 93 · Niveau pour accrocher un cadre, 94 · rapporteur
// ---------------------------------------------------------------------------------------------------

pub struct Rapporteur {
    c: Option<Capteurs>,
    vu: Vu,
    onglet: usize,
    zero: f32,
    lisse: f32,
    fige: Option<f32>,
}

impl Rapporteur {
    pub fn new() -> Self {
        Rapporteur { c: None, vu: Vu(Instant::now()), onglet: 0, zero: 0.0, lisse: 0.0, fige: None }
    }
}

impl Outil for Rapporteur {
    fn nom(&self) -> &'static str {
        "📐 Niveau de cadre et rapporteur"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.vu.cache() {
            self.c = None;
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.vu.0 = Instant::now();
        let c = self.c.get_or_insert_with(|| Capteurs::demarrer(true, false, false));
        let m = *c.m.lock().unwrap();
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        onglets(ui, &mut self.onglet, &["🖼 Cadre droit", "📐 Rapporteur"]);
        if !m.recu {
            ui.weak("En attente des capteurs…");
            return;
        }
        let brut = roulis(m.acc);
        let d = normaliser(brut - self.lisse);
        self.lisse = normaliser(self.lisse + d * 0.2);
        let a = self.lisse;
        let t = ui.available_width().min(340.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), t), egui::Sense::hover());
        let p = ui.painter();
        let centre = r.center();
        let rayon = t / 2.0 - 10.0;
        if self.onglet == 0 {
            // écart au plus proche angle droit : le bord du téléphone posé sur le cadre doit être horizontal
            let ecart = a - (a / 90.0).round() * 90.0;
            let droit = ecart.abs() < 0.3;
            let couleur = if droit { VERT } else if ecart.abs() < 2.0 { ORANGE } else { ROUGE };
            p.rect_filled(egui::Rect::from_center_size(centre, Vec2::new(rayon * 2.0, rayon * 1.2)), 12.0, Color32::from_rgb(60, 45, 35));
            p.rect_stroke(egui::Rect::from_center_size(centre, Vec2::new(rayon * 1.7, rayon * 0.9)), 4.0, Stroke::new(6.0_f32, Color32::from_rgb(200, 160, 90)), egui::StrokeKind::Middle);
            let e = (-ecart).to_radians();
            let dir = Vec2::new(e.cos(), e.sin());
            p.line_segment([centre - dir * rayon, centre + dir * rayon], Stroke::new(4.0_f32, couleur));
            p.line_segment([centre - Vec2::X * rayon, centre + Vec2::X * rayon], Stroke::new(1.0_f32, Color32::from_white_alpha(80)));
            ui.vertical_centered(|ui| {
                let t = if droit { "✔ Bien droit !".to_string() } else if ecart > 0.0 { format!("Remonte le côté droit de {:.1}°", ecart.abs()) } else { format!("Remonte le côté gauche de {:.1}°", ecart.abs()) };
                ui.label(RichText::new(t).size(26.0).strong().color(couleur));
            });
            ui.weak("Pose la tranche du téléphone sur le haut du cadre (debout ou couché), écran face à toi.");
        } else {
            let mesure = self.fige.unwrap_or(normaliser(a - self.zero));
            p.circle_filled(centre, rayon, ui.visuals().extreme_bg_color);
            for k in 0..72 {
                let g = (k as f32 * 5.0).to_radians();
                let dir = Vec2::new(g.cos(), g.sin());
                let l = if k % 18 == 0 { 26.0 } else if k % 2 == 0 { 14.0 } else { 8.0 };
                p.line_segment([centre + dir * (rayon - l), centre + dir * rayon], Stroke::new(1.5_f32, Color32::GRAY));
            }
            let g = (-mesure).to_radians();
            p.line_segment([centre, centre + Vec2::new(rayon, 0.0)], Stroke::new(2.0_f32, Color32::from_white_alpha(120)));
            p.line_segment([centre, centre + Vec2::new(g.cos(), g.sin()) * rayon], Stroke::new(4.0_f32, ROSE));
            p.text(centre + Vec2::new(0.0, rayon * 0.45), Align2::CENTER_CENTER, format!("{:.1}°", mesure.abs()), FontId::proportional(40.0), Color32::WHITE);
            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new("⓪ Mettre à zéro ici").size(18.0)).clicked() {
                    self.zero = a;
                    self.fige = None;
                }
                let t = if self.fige.is_some() { "▶ Reprendre" } else { "⏸ Figer la mesure" };
                if ui.button(RichText::new(t).size(18.0)).clicked() {
                    self.fige = if self.fige.is_some() { None } else { Some(mesure) };
                }
            });
            ui.weak("Pose la tranche du téléphone le long du premier côté, « Mettre à zéro », puis le long du second : l'angle entre les deux s'affiche.");
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 97 · Boussole vers un lieu (La Mecque, chez toi, n'importe où)
// ---------------------------------------------------------------------------------------------------

/// nom, latitude, longitude, déclinaison magnétique (degrés vers l'est, environ 2025)
const VILLES: [(&str, f64, f64, f32); 18] = [
    ("Paris", 48.857, 2.352, 1.5), ("Lyon", 45.764, 4.836, 2.5), ("Marseille", 43.296, 5.370, 2.8), ("Toulouse", 43.605, 1.444, 1.0),
    ("Bordeaux", 44.838, -0.579, 0.3), ("Lille", 50.629, 3.057, 1.4), ("Nantes", 47.218, -1.554, -0.3), ("Strasbourg", 48.573, 7.752, 3.0),
    ("Nice", 43.710, 7.262, 3.3), ("Rennes", 48.117, -1.678, -0.5), ("Bruxelles", 50.850, 4.352, 2.0), ("Genève", 46.204, 6.143, 3.0),
    ("Montréal", 45.502, -73.567, -13.5), ("Alger", 36.754, 3.059, 2.0), ("Casablanca", 33.573, -7.590, -0.5), ("Tunis", 36.806, 10.181, 3.8),
    ("Dakar", 14.716, -17.467, -4.0), ("Pointe-à-Pitre", 16.241, -61.533, -14.0),
];

const LA_MECQUE: (f64, f64) = (21.4225, 39.8262);

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Lieux {
    ville: usize,
    chez_moi: Option<(f64, f64)>,
    cible: usize, // 0 nord vrai, 1 nord magnétique, 2 La Mecque, 3 chez moi, 4 lieu au choix
    lieu: (f64, f64),
}

impl Default for Lieux {
    fn default() -> Self {
        Lieux { ville: 0, chez_moi: None, cible: 2, lieu: (48.8584, 2.2945) }
    }
}

fn cap_vers(de: (f64, f64), a: (f64, f64)) -> f32 {
    let (p1, p2) = (de.0.to_radians(), a.0.to_radians());
    let dl = (a.1 - de.1).to_radians();
    let y = dl.sin() * p2.cos();
    let x = p1.cos() * p2.sin() - p1.sin() * p2.cos() * dl.cos();
    ((y.atan2(x).to_degrees() + 360.0) % 360.0) as f32
}

fn distance_km(de: (f64, f64), a: (f64, f64)) -> f64 {
    let (p1, p2) = (de.0.to_radians(), a.0.to_radians());
    let (dp, dl) = (p2 - p1, (a.1 - de.1).to_radians());
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    6371.0 * 2.0 * h.sqrt().asin()
}

pub struct BoussoleLieu {
    c: Option<Capteurs>,
    vu: Vu,
    l: Lieux,
    lisse: f32,
    saisie: (String, String),
}

impl BoussoleLieu {
    pub fn new() -> Self {
        let l: Lieux = charger("boussole_lieu");
        let saisie = (l.lieu.0.to_string(), l.lieu.1.to_string());
        BoussoleLieu { c: None, vu: Vu(Instant::now()), l, lisse: 0.0, saisie }
    }
}

impl Outil for BoussoleLieu {
    fn nom(&self) -> &'static str {
        "🕋 Boussole vers un lieu"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.vu.cache() {
            self.c = None;
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.vu.0 = Instant::now();
        let avant = serde_json::to_string(&self.l).unwrap_or_default();
        let (ville, la, lo, decl) = VILLES[self.l.ville.min(VILLES.len() - 1)];
        let ici = (la, lo);
        ui.horizontal_wrapped(|ui| {
            ui.label("Je suis à");
            egui::ComboBox::from_id_salt("ville").selected_text(ville).show_ui(ui, |ui| {
                for (k, v) in VILLES.iter().enumerate() {
                    ui.selectable_value(&mut self.l.ville, k, v.0);
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["Nord", "Nord magnétique", "🕋 La Mecque", "🏠 Chez moi", "📍 Un lieu"].iter().enumerate() {
                ui.selectable_value(&mut self.l.cible, k, RichText::new(*n).size(16.0));
            }
        });
        let cible = match self.l.cible {
            2 => Some(LA_MECQUE),
            3 => self.l.chez_moi,
            4 => Some(self.l.lieu),
            _ => None,
        };
        if self.l.cible == 3 {
            match self.l.chez_moi {
                Some((a, b)) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Chez moi : {a:.3}, {b:.3}"));
                        if ui.small_button("Oublier").clicked() {
                            self.l.chez_moi = None;
                        }
                    });
                }
                None => {
                    ui.label("Indique où est chez toi (latitude et longitude, par exemple depuis une carte en ligne) :");
                }
            }
        }
        if self.l.cible == 4 || (self.l.cible == 3 && self.l.chez_moi.is_none()) {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.saisie.0).hint_text("latitude").desired_width(110.0));
                ui.add(egui::TextEdit::singleline(&mut self.saisie.1).hint_text("longitude").desired_width(110.0));
                let p = (self.saisie.0.trim().replace(',', ".").parse::<f64>(), self.saisie.1.trim().replace(',', ".").parse::<f64>());
                if let (Ok(a), Ok(b)) = p {
                    if (-90.0..=90.0).contains(&a) && (-180.0..=180.0).contains(&b) && ui.button("✔ Valider").clicked() {
                        if self.l.cible == 3 {
                            self.l.chez_moi = Some((a, b));
                        } else {
                            self.l.lieu = (a, b);
                        }
                    }
                }
            });
        }
        if serde_json::to_string(&self.l).unwrap_or_default() != avant {
            enregistrer("boussole_lieu", &self.l);
        }
        let c = self.c.get_or_insert_with(|| Capteurs::demarrer(true, true, false));
        let m = *c.m.lock().unwrap();
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        let Some(magnetique) = android::cap(m.acc, m.mag).filter(|_| m.recu) else {
            ui.weak("Tiens le téléphone à plat, loin des objets en métal.");
            return;
        };
        let vrai = if self.l.cible == 1 { magnetique } else { (magnetique + decl + 360.0) % 360.0 };
        let mut d = vrai - self.lisse;
        if d > 180.0 {
            d -= 360.0;
        }
        if d < -180.0 {
            d += 360.0;
        }
        self.lisse = (self.lisse + d * 0.15 + 360.0) % 360.0;
        let but = cible.map(|c| cap_vers(ici, c)).unwrap_or(0.0);
        let t = ui.available_width().min(320.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), t), egui::Sense::hover());
        let (p, centre, rayon) = (ui.painter(), r.center(), t / 2.0 - 8.0);
        p.circle_filled(centre, rayon, ui.visuals().extreme_bg_color);
        p.circle_stroke(centre, rayon, Stroke::new(3.0_f32, Color32::GRAY));
        for (k, n) in ["N", "E", "S", "O"].iter().enumerate() {
            let a = (k as f32 * 90.0 - self.lisse).to_radians();
            p.text(centre + Vec2::new(a.sin(), -a.cos()) * (rayon - 22.0), Align2::CENTER_CENTER, *n, FontId::proportional(22.0), if k == 0 { ROUGE } else { Color32::WHITE });
        }
        let a = (but - self.lisse).to_radians();
        let dir = Vec2::new(a.sin(), -a.cos());
        let pointe = centre + dir * (rayon - 40.0);
        p.line_segment([centre - dir * 30.0, pointe], Stroke::new(6.0_f32, VERT));
        let cote = Vec2::new(-dir.y, dir.x);
        p.add(egui::Shape::convex_polygon(vec![pointe + dir * 22.0, pointe + cote * 12.0, pointe - cote * 12.0], VERT, Stroke::NONE));
        let ecart = ((but - self.lisse + 540.0) % 360.0 - 180.0).abs();
        ui.vertical_centered(|ui| {
            let nom = ["le nord", "le nord magnétique", "La Mecque", "chez toi", "ton lieu"][self.l.cible];
            ui.label(RichText::new(if ecart < 4.0 { format!("✔ Tu regardes vers {nom}") } else { format!("Tourne-toi : {nom} est à {but:.0}°") }).size(24.0).strong());
            if let Some(c) = cible {
                ui.label(format!("à {:.0} km à vol d'oiseau depuis {ville}", distance_km(ici, c)));
            }
        });
        ui.weak("Tiens le téléphone à plat. Si la flèche hésite, fais un grand 8 en l'air pour recalibrer la boussole.");
    }
}

// ---------------------------------------------------------------------------------------------------
// 98 · Altimètre de randonnée (baromètre)
// ---------------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Reglage {
    p0: Option<f32>, // pression au niveau de la mer, après calage
}

pub struct Altimetre {
    c: Option<Capteurs>,
    vu: Vu,
    r: Reglage,
    lisse: Option<f32>,
    depart: Option<f32>,
    max: f32,
    min: f32,
    saisie: String,
}

fn altitude(p: f32, p0: f32) -> f32 {
    44330.0 * (1.0 - (p / p0).powf(1.0 / 5.255))
}

impl Altimetre {
    pub fn new() -> Self {
        Altimetre { c: None, vu: Vu(Instant::now()), r: charger("altimetre"), lisse: None, depart: None, max: f32::MIN, min: f32::MAX, saisie: String::new() }
    }
}

impl Outil for Altimetre {
    fn nom(&self) -> &'static str {
        "⛰ Altimètre"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.vu.cache() {
            self.c = None;
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.vu.0 = Instant::now();
        let c = self.c.get_or_insert_with(Capteurs::demarrer_barometre);
        let m = *c.m.lock().unwrap();
        ui.ctx().request_repaint_after(Duration::from_millis(200));
        let Some(p) = m.pression else {
            ui.label(RichText::new("En attente du baromètre…").size(18.0));
            ui.weak("Si rien ne vient, ce téléphone n'a sans doute pas de baromètre (beaucoup de petits modèles n'en ont pas).");
            return;
        };
        let l = self.lisse.map_or(p, |l| l + (p - l) * 0.1);
        self.lisse = Some(l);
        let p0 = self.r.p0.unwrap_or(1013.25);
        let alt = altitude(l, p0);
        self.max = self.max.max(alt);
        self.min = self.min.min(alt);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(format!("{alt:.0} m")).size(64.0).strong());
            ui.label(format!("pression de l'air : {l:.1} hPa"));
            if self.r.p0.is_none() {
                ui.colored_label(ORANGE, "Pas encore calé : l'altitude peut être fausse de 100 m selon la météo.");
            }
        });
        ui.separator();
        ui.label(RichText::new("Caler l'altimètre").strong());
        ui.horizontal_wrapped(|ui| {
            ui.label("Je suis à");
            ui.add(egui::TextEdit::singleline(&mut self.saisie).hint_text("altitude").desired_width(80.0));
            ui.label("m");
            if let Ok(h) = self.saisie.trim().parse::<f32>() {
                if ui.button("✔ Caler").clicked() {
                    self.r.p0 = Some(l / (1.0 - h / 44330.0).powf(5.255));
                    enregistrer("altimetre", &self.r);
                    self.max = h;
                    self.min = h;
                }
            }
        });
        ui.weak("Lis l'altitude sur un panneau, une carte ou au départ du sentier, puis cale. Refais-le chaque jour : la météo fait bouger la pression.");
        ui.separator();
        ui.label(RichText::new("Randonnée").strong());
        match self.depart {
            None => {
                if gros_bouton(ui, "▶ Partir (compter le dénivelé)") {
                    self.depart = Some(alt);
                    self.max = alt;
                    self.min = alt;
                }
            }
            Some(d) => {
                ui.label(RichText::new(format!("Depuis le départ : {:+.0} m", alt - d)).size(22.0));
                ui.label(format!("Point le plus haut : {:.0} m · le plus bas : {:.0} m", self.max, self.min));
                if ui.button("⏹ Terminer").clicked() {
                    self.depart = None;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 113 · Dé à secouer, 114 · balle magique
// ---------------------------------------------------------------------------------------------------

const REPONSES: [&str; 20] = [
    "C'est certain.", "Sans aucun doute.", "Oui, absolument.", "Tu peux compter dessus.", "Comme je le vois, oui.",
    "Très probablement.", "Ça s'annonce bien.", "Oui.", "Les signes disent oui.", "Réponse floue, réessaie.",
    "Redemande plus tard.", "Mieux vaut ne pas te le dire maintenant.", "Impossible à prédire.", "Concentre-toi et redemande.",
    "N'y compte pas.", "Ma réponse est non.", "Mes sources disent non.", "Ça ne s'annonce pas très bien.", "Très peu probable.", "Non.",
];

pub struct Secoue {
    c: Option<Capteurs>,
    vu: Vu,
    onglet: usize,
    nb_des: usize,
    des: Vec<u8>,
    reponse: Option<usize>,
    secousse: Option<Instant>,
    calme: Instant,
    graine: u64,
}

impl Secoue {
    pub fn new() -> Self {
        let graine = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        Secoue { c: None, vu: Vu(Instant::now()), onglet: 0, nb_des: 1, des: vec![], reponse: None, secousse: None, calme: Instant::now(), graine }
    }
    fn hasard(&mut self, n: usize) -> usize {
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 7;
        self.graine ^= self.graine << 17;
        (self.graine % n as u64) as usize
    }
    fn tirer(&mut self) {
        if self.onglet == 0 {
            self.des = (0..self.nb_des).map(|_| self.hasard(6) as u8 + 1).collect();
        } else {
            self.reponse = Some(self.hasard(REPONSES.len()));
        }
        android::vibrer(60);
    }
}

fn face(p: &egui::Painter, r: egui::Rect, n: u8) {
    p.rect_filled(r, r.width() * 0.15, Color32::WHITE);
    let pts: &[(f32, f32)] = match n {
        1 => &[(0.5, 0.5)],
        2 => &[(0.25, 0.25), (0.75, 0.75)],
        3 => &[(0.25, 0.25), (0.5, 0.5), (0.75, 0.75)],
        4 => &[(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)],
        5 => &[(0.25, 0.25), (0.75, 0.25), (0.5, 0.5), (0.25, 0.75), (0.75, 0.75)],
        _ => &[(0.25, 0.25), (0.75, 0.25), (0.25, 0.5), (0.75, 0.5), (0.25, 0.75), (0.75, 0.75)],
    };
    for &(x, y) in pts {
        p.circle_filled(r.min + Vec2::new(x, y) * r.width(), r.width() * 0.09, Color32::BLACK);
    }
}

impl Outil for Secoue {
    fn nom(&self) -> &'static str {
        "🎱 Secoue !"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.vu.cache() {
            self.c = None;
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.vu.0 = Instant::now();
        let c = self.c.get_or_insert_with(|| Capteurs::demarrer(true, false, false));
        let m = *c.m.lock().unwrap();
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        let avant = self.onglet;
        onglets(ui, &mut self.onglet, &["🎲 Dé", "🎱 Balle magique"]);
        if self.onglet != avant {
            self.reponse = None;
            self.des.clear();
        }
        // secousse : l'accélération s'écarte nettement de la pesanteur
        let g = (m.acc[0].powi(2) + m.acc[1].powi(2) + m.acc[2].powi(2)).sqrt();
        let agite = m.recu && (g - 9.81).abs() > 6.0;
        if agite {
            self.calme = Instant::now();
            if self.secousse.is_none() {
                self.secousse = Some(Instant::now());
                self.reponse = None;
            }
        } else if let Some(debut) = self.secousse {
            if self.calme.elapsed() > Duration::from_millis(350) {
                self.secousse = None;
                if debut.elapsed() > Duration::from_millis(500) {
                    self.tirer();
                }
            }
        }
        let secoue = self.secousse.is_some();
        if self.onglet == 0 {
            ui.horizontal_wrapped(|ui| {
                ui.label("Nombre de dés :");
                for n in 1..=3 {
                    ui.selectable_value(&mut self.nb_des, n, RichText::new(n.to_string()).size(18.0));
                }
            });
            let t = ui.available_width().min(360.0);
            let (r, rep) = ui.allocate_exact_size(Vec2::new(ui.available_width(), t * 0.6), egui::Sense::click());
            let p = ui.painter();
            let n = if self.des.is_empty() { self.nb_des } else { self.des.len() };
            let cote = (t / n as f32 * 0.7).min(130.0);
            for k in 0..n {
                let x = r.center().x + (k as f32 - (n as f32 - 1.0) / 2.0) * cote * 1.25;
                let bouge = if secoue { Vec2::new((ui.input(|i| i.time) as f32 * 40.0 + k as f32).sin() * 8.0, 0.0) } else { Vec2::ZERO };
                let rr = egui::Rect::from_center_size(egui::pos2(x, r.center().y) + bouge, Vec2::splat(cote));
                let v = if secoue { (ui.input(|i| i.time) * 12.0) as u8 % 6 + 1 } else { self.des.get(k).copied().unwrap_or(6) };
                face(p, rr, v);
            }
            if rep.clicked() {
                self.tirer();
            }
            ui.vertical_centered(|ui| {
                if !self.des.is_empty() && !secoue {
                    let total: u32 = self.des.iter().map(|d| *d as u32).sum();
                    ui.label(RichText::new(if self.des.len() > 1 { format!("Total : {total}") } else { format!("{total}") }).size(30.0).strong());
                }
                ui.weak("Secoue le téléphone (ou touche les dés) pour lancer.");
            });
        } else {
            let t = ui.available_width().min(320.0);
            let (r, rep) = ui.allocate_exact_size(Vec2::new(ui.available_width(), t), egui::Sense::click());
            let p = ui.painter();
            let rayon = t / 2.0 - 10.0;
            p.circle_filled(r.center(), rayon, Color32::from_rgb(20, 20, 25));
            p.circle_filled(r.center() + Vec2::new(-rayon * 0.35, -rayon * 0.35), rayon * 0.12, Color32::from_white_alpha(40));
            let fenetre = rayon * 0.55;
            p.circle_filled(r.center(), fenetre, Color32::from_rgb(25, 30, 90));
            let texte = if secoue { "…".to_string() } else { self.reponse.map_or("8".to_string(), |k| REPONSES[k].to_string()) };
            let police = if self.reponse.is_some() && !secoue { 17.0 } else { 60.0 };
            let galley = p.layout(texte, FontId::proportional(police), Color32::from_rgb(140, 190, 255), fenetre * 1.5);
            p.galley(r.center() - galley.size() / 2.0, galley, Color32::WHITE);
            if rep.clicked() {
                self.tirer();
            }
            ui.weak("Pose une question à voix haute, puis secoue le téléphone (ou touche la balle).");
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 122 · Lire les badges NFC, 123 · créer des badges qui lancent des actions
// ---------------------------------------------------------------------------------------------------

const ACTIONS_NFC: [(&str, &str); 4] = [("outils:lampe", "🔦 Allumer ou éteindre la lampe"), ("outils:vibrer", "📳 Faire vibrer le téléphone"), ("outils:sonner", "🔔 Faire sonner le téléphone 5 s"), ("outils:message", "💬 Afficher un message")];

pub struct BadgesNfc {
    vu: Vu,
    actif: bool,
    erreur: String,
    lus: Vec<(String, String, String)>,
    onglet: usize,
    genre: usize, // 0 lien, 1 texte, 2 action
    contenu: String,
    action: usize,
    attend: bool,
    resultat: String,
    lampe: bool,
    message: Option<(String, Instant)>,
}

impl BadgesNfc {
    pub fn new() -> Self {
        BadgesNfc { vu: Vu(Instant::now()), actif: false, erreur: String::new(), lus: vec![], onglet: 0, genre: 0, contenu: "https://".into(), action: 0, attend: false, resultat: String::new(), lampe: false, message: None }
    }
    fn agir(&mut self, contenu: &str) {
        let Some(a) = contenu.split(" | ").find(|c| c.starts_with("outils:")) else { return };
        match a.split(':').nth(1).unwrap_or("") {
            "lampe" => {
                self.lampe = !self.lampe;
                let _ = android::lampe(self.lampe);
            }
            "vibrer" => android::vibrer(400),
            "sonner" => android::sonner(5),
            "message" => {
                let t = a.splitn(3, ':').nth(2).unwrap_or("Bonjour !").to_string();
                self.message = Some((t, Instant::now()));
            }
            _ => {}
        }
    }
}

impl Outil for BadgesNfc {
    fn nom(&self) -> &'static str {
        "📶 Badges NFC"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.actif && self.vu.cache() {
            android::nfc_arreter();
            self.actif = false;
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        self.vu.0 = Instant::now();
        if !self.actif {
            self.erreur = android::nfc_demarrer();
            self.actif = self.erreur.is_empty();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        if !self.erreur.is_empty() {
            ui.colored_label(ROUGE, &self.erreur);
            if ui.button("Réessayer").clicked() {
                self.erreur.clear();
            }
            return;
        }
        for l in android::nfc_lire() {
            self.agir(&l.2);
            self.lus.insert(0, l);
            self.lus.truncate(30);
            android::vibrer(40);
        }
        let r = android::nfc_resultat();
        if !r.is_empty() {
            self.attend = false;
            self.resultat = if r == "ok" { "✔ Badge écrit !".into() } else { r };
        }
        if let Some((t, quand)) = &self.message {
            if quand.elapsed() < Duration::from_secs(8) {
                ui.vertical_centered(|ui| ui.label(RichText::new(t).size(30.0).strong().color(VERT)));
                ui.separator();
            }
        }
        onglets(ui, &mut self.onglet, &["📖 Lire", "✏ Écrire un badge"]);
        if self.onglet == 0 {
            ui.label(RichText::new("Approche un badge, une carte ou un porte-clés NFC du dos du téléphone.").size(17.0));
            ui.weak("Les badges créés ici avec une action la lancent quand cet outil est ouvert.");
            if self.lus.is_empty() {
                ui.weak("Aucun badge lu pour l'instant.");
            }
            for (id, techs, contenu) in &self.lus {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("🏷 {id}")).strong().monospace());
                    ui.weak(techs);
                    if contenu.is_empty() {
                        ui.weak("(vide ou protégé : cartes bancaires et de transport ne montrent rien)");
                    } else {
                        ui.label(contenu);
                    }
                });
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                for (k, n) in ["🔗 Lien internet", "📝 Texte", "⚡ Action Outils"].iter().enumerate() {
                    ui.selectable_value(&mut self.genre, k, RichText::new(*n).size(16.0));
                }
            });
            match self.genre {
                0 => {
                    ui.add(egui::TextEdit::singleline(&mut self.contenu).desired_width(f32::INFINITY));
                    ui.weak("N'importe quel téléphone qui touche le badge ouvrira ce lien, même sans Outils.");
                }
                1 => {
                    ui.add(egui::TextEdit::multiline(&mut self.contenu).desired_rows(3).desired_width(f32::INFINITY));
                    ui.weak("Par exemple le mot de passe du Wi-Fi pour les invités, ou « Ce vélo appartient à… ».");
                }
                _ => {
                    for (k, (_, n)) in ACTIONS_NFC.iter().enumerate() {
                        ui.radio_value(&mut self.action, k, *n);
                    }
                    if self.action == 3 {
                        ui.add(egui::TextEdit::singleline(&mut self.contenu).hint_text("le message").desired_width(f32::INFINITY));
                    }
                    ui.weak("Exemple : un badge sur la table de nuit qui allume la lampe.");
                }
            }
            let (genre, texte) = match self.genre {
                0 => ("lien", self.contenu.trim().to_string()),
                1 => ("texte", self.contenu.clone()),
                _ if self.action == 3 => ("lien", format!("outils:message:{}", self.contenu.trim())),
                _ => ("lien", ACTIONS_NFC[self.action].0.to_string()),
            };
            if self.attend {
                ui.label(RichText::new("📶 Approche maintenant un badge vierge du dos du téléphone…").size(18.0).color(ORANGE));
                if ui.button("Annuler").clicked() {
                    self.attend = false;
                    android::nfc_annuler();
                }
            } else if gros_bouton(ui, "✏ Écrire sur le prochain badge") && !texte.is_empty() {
                android::nfc_preparer(genre, &texte);
                self.attend = true;
                self.resultat.clear();
            }
            if !self.resultat.is_empty() {
                ui.label(RichText::new(&self.resultat).size(18.0));
            }
        }
    }
}
