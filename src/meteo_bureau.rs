//! 🌦 Météo sur le bureau : le vrai temps qu'il fait dehors tombe sur ton écran. Pluie, neige qui
//! s'entasse en bas, éclairs, feuilles qui volent avec le vent, brouillard, rayons de soleil ou étoiles.
//! L'effet passe dans une fenêtre transparente où les clics traversent (tes icônes restent utilisables).
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use crate::quotidien2::Ville;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Default, Debug)]
pub enum Temps {
    #[default]
    Auto,
    Soleil,
    Nuages,
    Pluie,
    Neige,
    Orage,
    Vent,
    Brouillard,
}

impl Temps {
    const CHOIX: [Temps; 8] = [Temps::Auto, Temps::Soleil, Temps::Nuages, Temps::Pluie, Temps::Neige, Temps::Orage, Temps::Vent, Temps::Brouillard];
    fn nom(self) -> &'static str {
        match self {
            Temps::Auto => "📡 Vraie météo",
            Temps::Soleil => "☀ Soleil",
            Temps::Nuages => "☁ Nuages",
            Temps::Pluie => "🌧 Pluie",
            Temps::Neige => "❄ Neige",
            Temps::Orage => "⛈ Orage",
            Temps::Vent => "🍃 Vent",
            Temps::Brouillard => "🌫 Brouillard",
        }
    }
    /// D'après le code météo WMO et le vent (km/h).
    fn depuis(code: u32, vent: f64) -> Temps {
        match code {
            95 | 96 | 99 => Temps::Orage,
            71 | 73 | 75 | 77 | 85 | 86 => Temps::Neige,
            51..=67 | 80..=82 => Temps::Pluie,
            45 | 48 => Temps::Brouillard,
            _ if vent >= 35.0 => Temps::Vent,
            3 => Temps::Nuages,
            _ => Temps::Soleil,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Reglages {
    choix: Temps,
    intensite: f32,
    devant: bool,
    actif: bool,
}

/// Ce que la vraie météo dit en ce moment.
#[derive(Clone, Default)]
struct Dehors {
    temps: Option<Temps>,
    texte: String,
    vent: f32,
    jour: bool,
}

#[derive(Clone, Copy)]
struct Goutte {
    p: Pos2,
    v: Vec2,
    t: f32,
}

/// Une scène animée (aperçu ou fenêtre sur le bureau), en coordonnées 0..1.
#[derive(Default)]
pub struct Scene {
    gouttes: Vec<Goutte>,
    neige_sol: Vec<f32>,
    eclair: f32,
    t: f32,
}

fn alea() -> f32 {
    hasard(10_000) as f32 / 10_000.0
}

impl Scene {
    fn avancer(&mut self, temps: Temps, vent: f32, intensite: f32, dt: f32) {
        self.t += dt;
        let n_voulu = match temps {
            Temps::Pluie => 260.0,
            Temps::Orage => 380.0,
            Temps::Neige => 200.0,
            Temps::Vent => 40.0,
            Temps::Soleil | Temps::Nuages => 30.0,
            _ => 0.0,
        } * intensite;
        let n_voulu = n_voulu as usize;
        let pousse = vent.clamp(-60.0, 60.0) / 60.0;
        while self.gouttes.len() < n_voulu {
            let (x, y) = (alea() * 1.4 - 0.2, -alea() * 0.3);
            let v = match temps {
                Temps::Pluie | Temps::Orage => Vec2::new(pousse * 0.3, 1.3 + alea() * 0.5),
                Temps::Neige => Vec2::new(pousse * 0.1, 0.08 + alea() * 0.08),
                Temps::Vent => Vec2::new(0.6 + alea() * 0.4, 0.05),
                _ => Vec2::new(0.0, 0.0),
            };
            let p = match temps {
                Temps::Vent => Pos2::new(-0.1, alea()),
                Temps::Soleil | Temps::Nuages => Pos2::new(alea(), alea()),
                _ => Pos2::new(x, y),
            };
            self.gouttes.push(Goutte { p, v, t: alea() * 6.0 });
        }
        self.gouttes.truncate(n_voulu);
        if self.neige_sol.len() != 80 {
            self.neige_sol = vec![0.0; 80];
        }
        for g in &mut self.gouttes {
            g.t += dt;
            match temps {
                Temps::Neige => {
                    g.p.x += (g.v.x + (g.t * 1.7).sin() * 0.03) * dt;
                    g.p.y += g.v.y * dt;
                }
                Temps::Vent => {
                    g.p += g.v * dt;
                    g.p.y += (g.t * 3.0).sin() * 0.002;
                }
                Temps::Soleil | Temps::Nuages => {
                    g.p.y -= 0.01 * dt;
                    g.p.x += (g.t * 0.7).sin() * 0.003 * dt;
                }
                _ => g.p += g.v * dt,
            }
            let fond = 1.0 - self.neige_sol.get(((g.p.x.clamp(0.0, 0.999)) * 80.0) as usize).copied().unwrap_or(0.0);
            if temps == Temps::Neige && g.p.y >= fond && (0.0..1.0).contains(&g.p.x) {
                let k = (g.p.x * 80.0) as usize;
                self.neige_sol[k] = (self.neige_sol[k] + 0.0008).min(0.06);
                g.p = Pos2::new(alea() * 1.4 - 0.2, -0.05);
            }
            if g.p.y > 1.05 || g.p.x > 1.15 || g.p.y < -0.4 {
                *g = Goutte { p: if temps == Temps::Vent { Pos2::new(-0.1, alea()) } else if matches!(temps, Temps::Soleil | Temps::Nuages) { Pos2::new(alea(), 1.0) } else { Pos2::new(alea() * 1.4 - 0.2, -0.05) }, ..*g };
            }
        }
        // la neige au sol fond doucement quand il ne neige plus
        if temps != Temps::Neige {
            for h in &mut self.neige_sol {
                *h = (*h - dt * 0.002).max(0.0);
            }
        } else {
            // et s'étale un peu
            for k in 1..79 {
                let m = (self.neige_sol[k - 1] + self.neige_sol[k + 1]) / 2.0;
                self.neige_sol[k] += (m - self.neige_sol[k]) * 0.02;
            }
        }
        self.eclair = (self.eclair - dt * 3.0).max(0.0);
        if temps == Temps::Orage && hasard(1000) < (dt * 120.0) as u64 + 1 && hasard(4) == 0 {
            self.eclair = 1.0;
        }
    }

    fn dessiner(&self, p: &egui::Painter, r: Rect, temps: Temps, jour: bool, fond: bool) {
        let at = |q: Pos2| r.min + Vec2::new(q.x * r.width(), q.y * r.height());
        if fond {
            let ciel = match (temps, jour) {
                (_, false) => Color32::from_rgb(12, 16, 40),
                (Temps::Soleil, _) => Color32::from_rgb(110, 175, 240),
                (Temps::Orage, _) => Color32::from_rgb(45, 50, 65),
                (Temps::Neige | Temps::Brouillard, _) => Color32::from_rgb(170, 180, 195),
                _ => Color32::from_rgb(110, 125, 145),
            };
            p.rect_filled(r, 6.0, ciel);
        }
        match temps {
            Temps::Pluie | Temps::Orage => {
                for g in &self.gouttes {
                    let a = at(g.p);
                    p.line_segment([a, a - g.v.normalized() * 14.0], Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(170, 200, 255, 150)));
                }
            }
            Temps::Neige => {
                for g in &self.gouttes {
                    p.circle_filled(at(g.p), 2.0 + (g.t * 13.0).sin().abs() * 1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 220));
                }
            }
            Temps::Vent => {
                for (k, g) in self.gouttes.iter().enumerate() {
                    let a = at(g.p);
                    let c = [Color32::from_rgb(200, 120, 40), Color32::from_rgb(170, 70, 30), Color32::from_rgb(220, 170, 50), Color32::from_rgb(120, 150, 50)][k % 4];
                    let ang = g.t * 5.0;
                    let d = Vec2::new(ang.cos(), ang.sin()) * 6.0;
                    p.add(egui::Shape::convex_polygon(vec![a - d, a + d.rot90() * 0.5, a + d, a - d.rot90() * 0.5], c, Stroke::NONE));
                    if k % 5 == 0 {
                        p.line_segment([a - Vec2::new(60.0, 0.0), a - Vec2::new(20.0, 0.0)], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 50)));
                    }
                }
            }
            Temps::Brouillard => {
                for k in 0..6 {
                    let y = r.top() + r.height() * (0.15 + k as f32 * 0.15);
                    let x = ((self.t * 0.02 * (1.0 + k as f32 * 0.3) + k as f32 * 0.37).rem_euclid(1.0) - 0.5) * r.width();
                    p.rect_filled(Rect::from_center_size(Pos2::new(r.center().x + x, y), Vec2::new(r.width() * 1.3, r.height() * 0.12)), r.height() * 0.06, Color32::from_rgba_unmultiplied(220, 225, 230, 45));
                }
            }
            Temps::Soleil | Temps::Nuages if jour => {
                if temps == Temps::Soleil {
                    let c = r.right_top() + Vec2::new(-r.width() * 0.08, r.height() * 0.1);
                    for k in 0..7 {
                        let a = 1.9 + k as f32 * 0.22 + (self.t * 0.2).sin() * 0.03;
                        p.line_segment([c, c + Vec2::angled(a) * r.width() * 0.45], Stroke::new(26.0_f32, Color32::from_rgba_unmultiplied(255, 235, 170, 5)));
                    }
                    p.circle_filled(c, 26.0, Color32::from_rgba_unmultiplied(255, 220, 120, 90));
                } else {
                    for k in 0..4 {
                        let x = ((self.t * 0.01 + k as f32 * 0.27).rem_euclid(1.3) - 0.15) * r.width();
                        let c = Pos2::new(r.left() + x, r.top() + r.height() * (0.08 + k as f32 * 0.05));
                        for d in [-30.0, 0.0, 30.0] {
                            p.circle_filled(c + Vec2::new(d, if d == 0.0 { -10.0 } else { 0.0 }), 28.0, Color32::from_rgba_unmultiplied(235, 240, 245, 60));
                        }
                    }
                }
                // poussières dorées
                for g in &self.gouttes {
                    p.circle_filled(at(g.p), 1.5, Color32::from_rgba_unmultiplied(255, 240, 180, 80));
                }
            }
            _ => {
                // nuit claire : étoiles qui scintillent
                for (k, g) in self.gouttes.iter().enumerate() {
                    let b = ((g.t * 2.0 + k as f32).sin() * 0.5 + 0.5) * 200.0;
                    p.circle_filled(at(Pos2::new(g.p.x, g.p.y * 0.4)), 1.6, Color32::from_rgba_unmultiplied(255, 255, 230, b as u8));
                }
            }
        }
        if self.eclair > 0.0 {
            p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, (self.eclair * 110.0) as u8));
        }
        if self.neige_sol.iter().any(|h| *h > 0.0) {
            let n = self.neige_sol.len();
            let mut pts: Vec<Pos2> = (0..n).map(|k| Pos2::new(r.left() + k as f32 / (n - 1) as f32 * r.width(), r.bottom() - self.neige_sol[k] * r.height())).collect();
            pts.push(r.right_bottom());
            pts.push(r.left_bottom());
            for (k, w) in pts.windows(2).enumerate().take(n - 1) {
                p.add(egui::Shape::convex_polygon(vec![w[0], w[1], Pos2::new(w[1].x, r.bottom()), Pos2::new(w[0].x, r.bottom())], Color32::from_rgba_unmultiplied(250, 252, 255, 235), Stroke::NONE));
                let _ = k;
            }
        }
    }
}

/// État partagé avec la fenêtre transparente (qui se redessine seule).
struct Partage {
    temps: Temps,
    vent: f32,
    jour: bool,
    intensite: f32,
    scene: Scene,
    tic: Instant,
}

pub struct MeteoBureau {
    r: Reglages,
    dehors: Arc<Mutex<Dehors>>,
    rafraichir: Arc<AtomicBool>,
    apercu: Scene,
    partage: Arc<Mutex<Partage>>,
    tic: Instant,
    ville: String,
    /// La météo n'est téléchargée que si l'effet est sur le bureau ou si l'outil est ouvert.
    utile: Arc<AtomicBool>,
    vu: Option<Instant>,
}

fn lire_dehors(v: &Ville) -> Result<Dehors, String> {
    let j: serde_json::Value = ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).user_agent("Outils").build()
        .get("https://api.open-meteo.com/v1/forecast")
        .query("latitude", &v.lat.to_string()).query("longitude", &v.lon.to_string())
        .query("current", "temperature_2m,weather_code,wind_speed_10m,is_day")
        .call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    let c = &j["current"];
    let code = c["weather_code"].as_u64().unwrap_or(0) as u32;
    let vent = c["wind_speed_10m"].as_f64().unwrap_or(0.0);
    let (e, d) = crate::quotidien2::code_meteo(code);
    Ok(Dehors {
        temps: Some(Temps::depuis(code, vent)),
        texte: format!("{e} {d}, {:.0} °C, vent {vent:.0} km/h", c["temperature_2m"].as_f64().unwrap_or(0.0)),
        vent: vent as f32,
        jour: c["is_day"].as_u64().unwrap_or(1) == 1,
    })
}

impl MeteoBureau {
    pub fn new() -> Self {
        let mut r: Reglages = charger("meteo_bureau");
        if r.intensite <= 0.0 {
            r.intensite = 1.0;
        }
        let dehors: Arc<Mutex<Dehors>> = Arc::new(Mutex::new(Dehors { jour: true, ..Default::default() }));
        let rafraichir = Arc::new(AtomicBool::new(true));
        let utile = Arc::new(AtomicBool::new(r.actif));
        let (d, f, u) = (dehors.clone(), rafraichir.clone(), utile.clone());
        std::thread::spawn(move || {
            let mut t = 0u32;
            loop {
                if u.load(Relaxed) && (f.swap(false, Relaxed) || t >= 900) {
                    t = 0;
                    let v: Ville = charger("meteo_ville");
                    if v.nom.is_empty() {
                        d.lock().unwrap().texte = "Choisis ta ville dans l'outil 🌤 Météo pour avoir le vrai temps.".into();
                    } else {
                        match lire_dehors(&v) {
                            Ok(x) => *d.lock().unwrap() = x,
                            Err(e) => d.lock().unwrap().texte = format!("Météo indisponible ({e})."),
                        }
                    }
                }
                std::thread::sleep(Duration::from_secs(2));
                t += 2;
            }
        });
        let ville = charger::<Ville>("meteo_ville").nom;
        let partage = Arc::new(Mutex::new(Partage { temps: Temps::Soleil, vent: 0.0, jour: true, intensite: 1.0, scene: Scene::default(), tic: Instant::now() }));
        MeteoBureau { r, dehors, rafraichir, apercu: Scene::default(), partage, tic: Instant::now(), ville, utile, vu: None }
    }

    fn temps(&self) -> (Temps, f32, bool) {
        let d = self.dehors.lock().unwrap();
        match self.r.choix {
            Temps::Auto => (d.temps.unwrap_or(Temps::Soleil), d.vent, d.jour),
            t => (t, if t == Temps::Vent { 45.0 } else { d.vent.min(20.0) }, d.jour || d.temps.is_none()),
        }
    }
}

impl Outil for MeteoBureau {
    fn nom(&self) -> &'static str {
        "🌦 Météo sur le bureau"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        self.r.actif.then(|| format!("{} sur le bureau", self.temps().0.nom()))
    }
    fn tic(&mut self, ctx: &egui::Context) {
        self.utile.store(self.r.actif || self.vu.is_some_and(|v| v.elapsed() < Duration::from_secs(5)), Relaxed);
        let (temps, vent, jour) = self.temps();
        {
            let mut p = self.partage.lock().unwrap();
            p.temps = temps;
            p.vent = vent;
            p.jour = jour;
            p.intensite = self.r.intensite;
        }
        #[cfg(not(target_os = "android"))]
        if self.r.actif {
            let taille = ctx.input(|i| i.viewport().monitor_size).unwrap_or(Vec2::new(1920.0, 1080.0));
            let mut vp = egui::ViewportBuilder::default().with_title("Météo sur le bureau").with_position([0.0, 0.0]).with_inner_size(taille)
                .with_decorations(false).with_transparent(true).with_mouse_passthrough(true).with_taskbar(false).with_resizable(false);
            if self.r.devant {
                vp = vp.with_always_on_top();
            }
            let partage = self.partage.clone();
            ctx.show_viewport_deferred(egui::ViewportId::from_hash_of("meteo_bureau"), vp, move |ctx, _| {
                let mut p = partage.lock().unwrap();
                let dt = p.tic.elapsed().as_secs_f32().min(0.1);
                p.tic = Instant::now();
                let (t, v, j, i) = (p.temps, p.vent, p.jour, p.intensite);
                p.scene.avancer(t, v, i, dt);
                egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
                    let r = ui.max_rect();
                    p.scene.dessiner(ui.painter(), r, t, j, false);
                });
                ctx.request_repaint_after(Duration::from_millis(33));
            });
        }
        #[cfg(target_os = "android")]
        let _ = ctx;
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = self.tic.elapsed().as_secs_f32().min(0.1);
        self.tic = Instant::now();
        self.vu = Some(Instant::now());
        self.utile.store(true, Relaxed);
        ui.heading("Météo sur le bureau");
        let texte = self.dehors.lock().unwrap().texte.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(if self.ville.is_empty() { "Dehors".to_string() } else { format!("Dehors à {}", self.ville.split(',').next().unwrap_or("")) }).strong());
            ui.label(if texte.is_empty() { "chargement…".to_string() } else { texte });
            if ui.small_button("🔄").clicked() {
                self.ville = charger::<Ville>("meteo_ville").nom;
                self.rafraichir.store(true, Relaxed);
            }
        });
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            for t in Temps::CHOIX {
                if ui.selectable_label(self.r.choix == t, t.nom()).clicked() {
                    self.r.choix = t;
                    change = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Intensité");
            change |= crate::outil::curseur(ui, egui::Slider::new(&mut self.r.intensite, 0.2..=2.5).show_value(false)).changed();
        });
        #[cfg(not(target_os = "android"))]
        ui.horizontal_wrapped(|ui| {
            let t = if self.r.actif { "⏹ Enlever du bureau" } else { "▶ Mettre sur le bureau" };
            if ui.add(egui::Button::new(RichText::new(t).size(16.0)).fill(if self.r.actif { Color32::from_rgb(120, 40, 60) } else { Color32::from_rgb(40, 110, 70) })).clicked() {
                self.r.actif = !self.r.actif;
                change = true;
            }
            change |= ui.checkbox(&mut self.r.devant, "Par-dessus toutes les fenêtres").on_hover_text("Sinon, l'effet reste sur le bureau, derrière tes fenêtres").changed();
        });
        #[cfg(not(target_os = "android"))]
        ui.weak("Les clics traversent l'effet : tes icônes restent utilisables. La neige s'entasse en bas et fond quand elle s'arrête.");
        if change {
            enregistrer("meteo_bureau", &self.r);
        }
        let (temps, vent, jour) = self.temps();
        self.apercu.avancer(temps, vent, self.r.intensite, dt);
        let w = ui.available_width();
        let h = (w * 0.6).min(ui.available_height() - 8.0).max(150.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
        let p = ui.painter_at(rect);
        self.apercu.dessiner(&p, rect, temps, jour, true);
        // quelques « icônes » pour voir l'effet dessus
        for (k, e) in ["📁", "🗑", "🎮", "📄"].iter().enumerate() {
            let c = rect.left_top() + Vec2::new(30.0, 30.0 + k as f32 * 52.0);
            if c.y < rect.bottom() - 20.0 {
                p.text(c, egui::Align2::CENTER_CENTER, *e, egui::FontId::proportional(26.0), Color32::WHITE);
            }
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}
