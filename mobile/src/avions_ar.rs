//! Avions en réalité augmentée : pointe le téléphone vers un avion dans le ciel, Outils te dit
//! lequel c'est (compagnie, d'où il vient, où il va).
use crate::android::{Camera, Capteurs};
use crate::ciel_ar::{projeter, repere, repere_manuel, vecteur};
use crate::ciel_direct::{compagnie, hauteur_angulaire, lieu, lire_avions, lire_route, modele, Avion, Details};
use crate::outil::{Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct AvionsAr {
    capteurs: Option<Capteurs>,
    cam: Option<Camera>,
    tex: Option<egui::TextureHandle>,
    acc: [f32; 3],
    mag: [f32; 3],
    manuel: (f32, f32),
    avions: Arc<Mutex<Vec<Avion>>>,
    occupe: Arc<AtomicBool>,
    dernier: Option<Instant>,
    etat: Arc<Mutex<String>>,
    choisi: Option<String>,
    details: Arc<Mutex<Option<(String, Details)>>>,
}

impl AvionsAr {
    pub fn new() -> Self {
        AvionsAr { capteurs: None, cam: None, tex: None, acc: [0.0, 0.0, 9.8], mag: [0.0, 30.0, -30.0], manuel: (180.0, 20.0), avions: Arc::default(), occupe: Arc::default(), dernier: None, etat: Arc::default(), choisi: None, details: Arc::default() }
    }
    fn actualiser(&mut self) {
        if self.occupe.swap(true, Relaxed) {
            return;
        }
        self.dernier = Some(Instant::now());
        let (l, av, et, oc) = (lieu(), self.avions.clone(), self.etat.clone(), self.occupe.clone());
        std::thread::spawn(move || {
            let r = ureq::get(&format!("https://api.adsb.lol/v2/point/{:.4}/{:.4}/60", l.lat, l.lon)).timeout(Duration::from_secs(20)).call().map_err(|e| e.to_string()).and_then(|r| r.into_json::<serde_json::Value>().map_err(|e| e.to_string()));
            match r {
                Ok(j) => {
                    let v: Vec<Avion> = lire_avions(&j, l.lat, l.lon).into_iter().filter(|a| a.altitude.is_some()).collect();
                    *et.lock().unwrap() = format!("{} avion(s) en vol autour de {}", v.len(), l.nom);
                    *av.lock().unwrap() = v;
                }
                Err(e) => *et.lock().unwrap() = format!("✖ {e}"),
            }
            oc.store(false, Relaxed);
        });
    }
}

impl Outil for AvionsAr {
    fn nom(&self) -> &'static str {
        "✈ Viser un avion"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.dernier.is_none_or(|d| d.elapsed() > Duration::from_secs(10)) {
            self.actualiser();
        }
        let capteurs = self.capteurs.get_or_insert_with(|| Capteurs::demarrer(true, true, false));
        let m = *capteurs.m.lock().unwrap();
        if m.recu {
            for k in 0..3 {
                self.acc[k] += (m.acc[k] - self.acc[k]) * 0.15;
                self.mag[k] += (m.mag[k] - self.mag[k]) * 0.15;
            }
        }
        ui.horizontal_wrapped(|ui| {
            if self.occupe.load(Relaxed) {
                ui.spinner();
            }
            ui.label(self.etat.lock().unwrap().clone());
        });
        if self.cam.is_none() {
            if crate::android::a_permission("android.permission.CAMERA") {
                self.cam = Some(Camera::demarrer_avec(true));
            } else {
                if ui.button("📷 Autoriser la caméra").clicked() {
                    crate::android::demander(&["android.permission.CAMERA"]);
                }
                crate::commun::refus_ui(ui, "android.permission.CAMERA");
            }
        }
        if let Some(c) = &self.cam {
            if let Some((l, h, rgb)) = c.couleur.lock().unwrap().take() {
                let t = crate::pc_tel::tourner(l, h, &rgb, 3);
                let img = egui::ColorImage::from_rgb([h, l], &t);
                match &mut self.tex {
                    Some(x) => x.set(img, Default::default()),
                    None => self.tex = Some(ui.ctx().load_texture("avions_cam", img, Default::default())),
                }
            }
        }
        let taille = Vec2::new(ui.available_width(), (ui.available_height() - 150.0).max(300.0));
        let (zone, rep) = ui.allocate_exact_size(taille, Sense::click_and_drag());
        let p = ui.painter_at(zone);
        let rp = if m.recu { repere(self.acc, self.mag) } else { None };
        let rp = rp.unwrap_or_else(|| {
            let d = rep.drag_delta();
            self.manuel.0 = (self.manuel.0 - d.x * 0.25).rem_euclid(360.0);
            self.manuel.1 = (self.manuel.1 + d.y * 0.25).clamp(-10.0, 89.0);
            repere_manuel(self.manuel.0, self.manuel.1)
        });
        let centre = zone.center();
        let f = (zone.height() / 2.0) / (62.0f32.to_radians() / 2.0).tan();
        match &self.tex {
            Some(t) => {
                let s = t.size_vec2();
                let e = (zone.width() / s.x).max(zone.height() / s.y);
                egui::Image::new(t).paint_at(ui, Rect::from_center_size(centre, s * e));
            }
            None => {
                p.rect_filled(zone, 0.0, Color32::from_rgb(70, 130, 200));
            }
        }
        let avions = self.avions.lock().unwrap().clone();
        let mut places: Vec<(Pos2, String)> = vec![];
        for a in &avions {
            let haut = hauteur_angulaire(a.altitude.unwrap_or(0.0) / 1000.0, a.distance);
            if haut < -1.0 {
                continue;
            }
            let Some(q) = projeter(vecteur(haut, a.azimut), rp, centre, f) else { continue };
            if !zone.expand(30.0).contains(q) {
                continue;
            }
            let sel = self.choisi.as_deref() == Some(a.hex.as_str());
            let col = if sel { Color32::from_rgb(255, 110, 170) } else { Color32::from_rgb(255, 230, 90) };
            p.circle_stroke(q, 16.0, Stroke::new(2.5_f32, col));
            let nom = if a.vol.is_empty() { a.immat.clone() } else { a.vol.clone() };
            let texte = format!("{nom} {}\n{:.0} m · {:.0} km", compagnie(&a.vol).unwrap_or(""), a.altitude.unwrap_or(0.0), a.distance);
            let g = p.layout(texte, FontId::proportional(13.0), Color32::WHITE, 220.0);
            let r = Rect::from_min_size(q + Vec2::new(20.0, -18.0), g.size() + Vec2::splat(8.0));
            p.rect_filled(r, 6.0, Color32::from_black_alpha(160));
            p.galley(r.min + Vec2::splat(4.0), g, Color32::WHITE);
            places.push((q, a.hex.clone()));
        }
        p.circle_stroke(centre, 26.0, Stroke::new(1.5_f32, Color32::from_white_alpha(170)));
        if rep.clicked() {
            if let Some(h) = rep.interact_pointer_pos() {
                if let Some((_, hex)) = places.iter().filter(|(q, _)| q.distance(h) < 60.0).min_by(|a, b| a.0.distance(h).total_cmp(&b.0.distance(h))) {
                    self.choisi = Some(hex.clone());
                    *self.details.lock().unwrap() = None;
                    if let Some(a) = avions.iter().find(|a| &a.hex == hex).cloned() {
                        let d = self.details.clone();
                        std::thread::spawn(move || {
                            let r = ureq::get(&format!("https://api.adsbdb.com/v0/callsign/{}", a.vol)).timeout(Duration::from_secs(15)).call().ok().and_then(|r| r.into_json::<serde_json::Value>().ok());
                            *d.lock().unwrap() = Some((a.hex.clone(), r.map(|j| lire_route(&j)).unwrap_or_default()));
                        });
                    }
                }
            }
        }
        // l'avion au centre du viseur, ou celui touché
        let au_centre = places.iter().filter(|(q, _)| q.distance(centre) < 60.0).min_by(|a, b| a.0.distance(centre).total_cmp(&b.0.distance(centre))).map(|x| x.1.clone());
        let montre = self.choisi.clone().or(au_centre);
        if let Some(a) = montre.and_then(|h| avions.iter().find(|a| a.hex == h)) {
            ui.label(RichText::new(format!("✈ {} · {}", if a.vol.is_empty() { &a.immat } else { &a.vol }, compagnie(&a.vol).unwrap_or(""))).size(18.0).strong());
            if let Some((_, d)) = self.details.lock().unwrap().clone().filter(|d| d.0 == a.hex) {
                if !d.depart.is_empty() {
                    ui.label(format!("🛫 {} → 🛬 {}", d.depart, d.arrivee));
                }
            }
            ui.label(format!("{} · {:.0} m d'altitude · {:.0} km/h · à {:.0} km", modele(&a.modele), a.altitude.unwrap_or(0.0), a.vitesse, a.distance));
        } else {
            ui.weak(if m.recu { "Pointe le téléphone vers un avion, ou touche une étiquette." } else { "Pas de boussole : glisse le doigt pour regarder autour de toi." });
        }
        ui.weak("Ta ville se règle dans « Avions au-dessus de chez toi » ou le planétarium.");
        ui.ctx().request_repaint();
    }
}
