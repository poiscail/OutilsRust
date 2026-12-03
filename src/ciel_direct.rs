//! Le ciel en direct, au-dessus de chez toi :
//! * ✈ Avions : les avions qui passent en ce moment (données publiques ADS-B d'adsb.lol), leur
//!   compagnie, d'où ils viennent et où ils vont (adsbdb.com), leur photo (planespotters.net) ;
//! * 🌌 Aurores boréales : la météo de l'espace (NOAA SWPC), les chances d'en voir une ce soir depuis
//!   chez toi, et une alerte quand ça vaut le coup de regarder.
//!
//! Le lieu est le même que celui du planétarium.
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------------------------------
// Lieu (commun avec le planétarium) et petits calculs
// ---------------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Lieu {
    pub nom: String,
    pub lat: f64,
    pub lon: f64,
}

impl Default for Lieu {
    fn default() -> Self {
        Lieu { nom: "Paris".into(), lat: 48.857, lon: 2.352 }
    }
}

pub fn lieu() -> Lieu {
    charger("planetarium_lieu")
}

/// Champ « ta ville » + bouton de recherche. Renvoie vrai si le lieu a changé.
pub fn choisir_lieu(ui: &mut egui::Ui, l: &mut Lieu, saisie: &mut String, message: &mut String) -> bool {
    let mut change = false;
    ui.label(format!("📍 {}", l.nom));
    ui.add(egui::TextEdit::singleline(saisie).hint_text("ta ville").desired_width(130.0));
    if ui.button("🔎").on_hover_text("Changer de ville").clicked() && !saisie.trim().is_empty() {
        let r: Option<serde_json::Value> = ureq::get("https://geocoding-api.open-meteo.com/v1/search").query("name", saisie.trim()).query("language", "fr").query("count", "1").timeout(Duration::from_secs(15)).call().ok().and_then(|r| r.into_json().ok());
        match r.as_ref().and_then(|j| j["results"].get(0)) {
            Some(v) => {
                *l = Lieu { nom: v["name"].as_str().unwrap_or("?").into(), lat: v["latitude"].as_f64().unwrap_or(0.0), lon: v["longitude"].as_f64().unwrap_or(0.0) };
                enregistrer("planetarium_lieu", l);
                saisie.clear();
                message.clear();
                change = true;
            }
            None => *message = "ville introuvable".into(),
        }
    }
    change
}

/// Distance (km) et cap (degrés, 0 = nord) d'un point vu depuis un autre.
pub fn distance_cap(lat0: f64, lon0: f64, lat: f64, lon: f64) -> (f64, f64) {
    let (p1, p2) = (lat0.to_radians(), lat.to_radians());
    let dl = (lon - lon0).to_radians();
    let a = ((p2 - p1) / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    let d = 2.0 * 6371.0 * a.sqrt().asin();
    let y = dl.sin() * p2.cos();
    let x = p1.cos() * p2.sin() - p1.sin() * p2.cos() * dl.cos();
    (d, (y.atan2(x).to_degrees() + 360.0) % 360.0)
}

/// Hauteur au-dessus de l'horizon (degrés) d'un objet à `alt_km` d'altitude et `dist_km` au sol.
pub fn hauteur_angulaire(alt_km: f64, dist_km: f64) -> f64 {
    // la Terre est ronde : l'objet « descend » de d²/2R
    let chute = dist_km * dist_km / (2.0 * 6371.0);
    (alt_km - chute).atan2(dist_km.max(0.01)).to_degrees()
}

pub fn direction(cap: f64) -> &'static str {
    ["nord", "nord-est", "est", "sud-est", "sud", "sud-ouest", "ouest", "nord-ouest"][(((cap + 22.5) / 45.0) as usize) % 8]
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).user_agent("Outils (application de bureau ; github.com/poiscail/OutilsRust)").build()
}

fn json(url: &str) -> Result<serde_json::Value, String> {
    agent().get(url).call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------------------------------
// ✈ Avions
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Avion {
    pub hex: String,
    pub vol: String,
    pub immat: String,
    pub modele: String,
    pub lat: f64,
    pub lon: f64,
    /// mètres ; None = au sol
    pub altitude: Option<f64>,
    pub vitesse: f64,
    pub cap: f64,
    /// m/s, positif en montée
    pub vario: f64,
    pub distance: f64,
    pub azimut: f64,
}

/// Lit la réponse d'adsb.lol (`/v2/point/lat/lon/rayon`).
pub fn lire_avions(j: &serde_json::Value, lat0: f64, lon0: f64) -> Vec<Avion> {
    let mut v: Vec<Avion> = j["ac"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let (lat, lon) = (a["lat"].as_f64()?, a["lon"].as_f64()?);
            let (distance, azimut) = distance_cap(lat0, lon0, lat, lon);
            Some(Avion {
                hex: a["hex"].as_str().unwrap_or("").to_string(),
                vol: a["flight"].as_str().unwrap_or("").trim().to_string(),
                immat: a["r"].as_str().unwrap_or("").to_string(),
                modele: a["t"].as_str().unwrap_or("").to_string(),
                lat,
                lon,
                altitude: a["alt_baro"].as_f64().or(a["alt_geom"].as_f64()).map(|f| f * 0.3048),
                vitesse: a["gs"].as_f64().unwrap_or(0.0) * 1.852,
                cap: a["track"].as_f64().or(a["true_heading"].as_f64()).unwrap_or(0.0),
                vario: a["baro_rate"].as_f64().or(a["geom_rate"].as_f64()).unwrap_or(0.0) * 0.00508,
                distance,
                azimut,
            })
        })
        .collect();
    v.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    v
}

const COMPAGNIES: [(&str, &str); 56] = [
    ("AFR", "Air France"), ("TVF", "Transavia France"), ("TRA", "Transavia"), ("EZY", "easyJet"), ("EJU", "easyJet Europe"), ("EZS", "easyJet Suisse"),
    ("RYR", "Ryanair"), ("RUK", "Ryanair UK"), ("MAY", "Malta Air (Ryanair)"), ("WZZ", "Wizz Air"), ("VLG", "Vueling"), ("IBE", "Iberia"),
    ("BAW", "British Airways"), ("DLH", "Lufthansa"), ("EWG", "Eurowings"), ("KLM", "KLM"), ("SWR", "Swiss"), ("AUA", "Austrian"),
    ("BEL", "Brussels Airlines"), ("TAP", "TAP Portugal"), ("ITY", "ITA Airways"), ("SAS", "SAS"), ("FIN", "Finnair"), ("AEE", "Aegean"),
    ("VOE", "Volotea"), ("CRL", "Corsair"), ("FWI", "Air Caraïbes"), ("FBU", "French Bee"), ("AEA", "Air Europa"), ("LOT", "LOT Polish"),
    ("UAE", "Emirates"), ("QTR", "Qatar Airways"), ("ETD", "Etihad"), ("THY", "Turkish Airlines"), ("PGT", "Pegasus"), ("SVA", "Saudia"),
    ("RAM", "Royal Air Maroc"), ("DAH", "Air Algérie"), ("TAR", "Tunisair"), ("MSR", "EgyptAir"), ("ELY", "El Al"), ("DAL", "Delta"),
    ("AAL", "American Airlines"), ("UAL", "United"), ("ACA", "Air Canada"), ("TSC", "Air Transat"), ("CCA", "Air China"), ("CES", "China Eastern"),
    ("SIA", "Singapore Airlines"), ("JAL", "Japan Airlines"), ("ANA", "All Nippon Airways"), ("FDX", "FedEx"), ("UPS", "UPS"), ("DHK", "DHL"),
    ("CTM", "Armée de l'air française"), ("FAF", "Armée de l'air française"),
];

pub fn compagnie(vol: &str) -> Option<&'static str> {
    let p = vol.get(..3)?;
    COMPAGNIES.iter().find(|c| c.0 == p).map(|c| c.1)
}

const MODELES: [(&str, &str); 44] = [
    ("A318", "Airbus A318"), ("A319", "Airbus A319"), ("A320", "Airbus A320"), ("A321", "Airbus A321"), ("A19N", "Airbus A319neo"), ("A20N", "Airbus A320neo"),
    ("A21N", "Airbus A321neo"), ("A332", "Airbus A330-200"), ("A333", "Airbus A330-300"), ("A339", "Airbus A330-900neo"), ("A359", "Airbus A350-900"), ("A35K", "Airbus A350-1000"),
    ("A388", "Airbus A380"), ("BCS1", "Airbus A220-100"), ("BCS3", "Airbus A220-300"), ("B737", "Boeing 737-700"), ("B738", "Boeing 737-800"), ("B739", "Boeing 737-900"),
    ("B38M", "Boeing 737 MAX 8"), ("B39M", "Boeing 737 MAX 9"), ("B744", "Boeing 747-400"), ("B748", "Boeing 747-8"), ("B752", "Boeing 757-200"), ("B763", "Boeing 767-300"),
    ("B772", "Boeing 777-200"), ("B77W", "Boeing 777-300ER"), ("B77L", "Boeing 777F"), ("B788", "Boeing 787-8"), ("B789", "Boeing 787-9"), ("B78X", "Boeing 787-10"),
    ("E170", "Embraer 170"), ("E190", "Embraer 190"), ("E195", "Embraer 195"), ("E290", "Embraer 190-E2"), ("E295", "Embraer 195-E2"), ("CRJ9", "Bombardier CRJ900"),
    ("AT72", "ATR 72"), ("AT76", "ATR 72-600"), ("AT75", "ATR 72-500"), ("DH8D", "Dash 8 Q400"), ("C172", "Cessna 172 (avion léger)"), ("PC12", "Pilatus PC-12"),
    ("EC35", "Hélicoptère H135"), ("A400", "Airbus A400M (militaire)"),
];

pub fn modele(code: &str) -> String {
    MODELES.iter().find(|m| m.0 == code).map(|m| m.1.to_string()).unwrap_or_else(|| code.to_string())
}

/// Infos détaillées d'un vol (route, compagnie) et photo de l'avion.
#[derive(Clone, Debug, Default)]
pub struct Details {
    pub compagnie: String,
    pub vol_iata: String,
    pub depart: String,
    pub arrivee: String,
    pub photo: Option<(egui::ColorImage, String)>,
}

pub fn lire_route(j: &serde_json::Value) -> Details {
    let r = &j["response"]["flightroute"];
    let lieu = |x: &serde_json::Value| -> String {
        if x.is_null() {
            return String::new();
        }
        let ville = x["municipality"].as_str().unwrap_or("");
        let pays = x["country_name"].as_str().unwrap_or("");
        let code = x["iata_code"].as_str().unwrap_or("");
        format!("{ville}{}{}", if pays.is_empty() { String::new() } else { format!(", {pays}") }, if code.is_empty() { String::new() } else { format!(" ({code})") })
    };
    Details { compagnie: r["airline"]["name"].as_str().unwrap_or("").to_string(), vol_iata: r["callsign_iata"].as_str().unwrap_or("").to_string(), depart: lieu(&r["origin"]), arrivee: lieu(&r["destination"]), photo: None }
}

fn charger_details(a: &Avion) -> Details {
    let mut d = if a.vol.is_empty() { Details::default() } else { json(&format!("https://api.adsbdb.com/v0/callsign/{}", a.vol)).map(|j| lire_route(&j)).unwrap_or_default() };
    if !a.hex.is_empty() {
        if let Ok(j) = json(&format!("https://api.planespotters.net/pub/photos/hex/{}", a.hex)) {
            let p = &j["photos"][0];
            if let Some(u) = p["thumbnail_large"]["src"].as_str() {
                if let Ok(r) = agent().get(u).call() {
                    let mut b = vec![];
                    let _ = std::io::Read::read_to_end(&mut r.into_reader(), &mut b);
                    if let Ok(i) = image::load_from_memory(&b) {
                        let i = i.to_rgba8();
                        d.photo = Some((egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), format!("Photo : {} (planespotters.net)", p["photographer"].as_str().unwrap_or("?"))));
                    }
                }
            }
        }
    }
    d
}

pub struct Avions {
    lieu: Lieu,
    saisie: String,
    message: String,
    rayon: f32,
    avions: Arc<Mutex<Vec<Avion>>>,
    etat: Arc<Mutex<String>>,
    occupe: Arc<AtomicBool>,
    dernier: Option<Instant>,
    choisi: Option<String>,
    details: Arc<Mutex<Option<(String, Details)>>>,
    photo: Option<(String, egui::TextureHandle)>,
}

impl Avions {
    pub fn new() -> Self {
        Avions { lieu: lieu(), saisie: String::new(), message: String::new(), rayon: 60.0, avions: Arc::default(), etat: Arc::default(), occupe: Arc::default(), dernier: None, choisi: None, details: Arc::default(), photo: None }
    }
    fn actualiser(&mut self) {
        if self.occupe.swap(true, Relaxed) {
            return;
        }
        self.dernier = Some(Instant::now());
        let (l, r, av, et, oc) = (self.lieu.clone(), self.rayon, self.avions.clone(), self.etat.clone(), self.occupe.clone());
        std::thread::spawn(move || {
            // le service compte en milles nautiques
            let nm = (r / 1.852).ceil().clamp(5.0, 250.0);
            match json(&format!("https://api.adsb.lol/v2/point/{:.4}/{:.4}/{nm}", l.lat, l.lon)) {
                Ok(j) => {
                    let v: Vec<Avion> = lire_avions(&j, l.lat, l.lon).into_iter().filter(|a| a.distance <= r as f64).collect();
                    *et.lock().unwrap() = format!("{} avion(s) dans un rayon de {r:.0} km", v.len());
                    *av.lock().unwrap() = v;
                }
                Err(e) => *et.lock().unwrap() = format!("✖ {e}"),
            }
            oc.store(false, Relaxed);
        });
    }
}

impl Outil for Avions {
    fn nom(&self) -> &'static str {
        "✈ Avions au-dessus de chez toi"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("✈ Avions au-dessus de chez toi");
            if choisir_lieu(ui, &mut self.lieu, &mut self.saisie, &mut self.message) {
                self.dernier = None;
            }
            ui.label(&self.message);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Rayon");
            if crate::outil::curseur(ui, egui::Slider::new(&mut self.rayon, 10.0..=200.0).suffix(" km")).drag_stopped() {
                self.dernier = None;
            }
            if ui.button("🔄").clicked() {
                self.dernier = None;
            }
            if self.occupe.load(Relaxed) {
                ui.spinner();
            }
            ui.label(self.etat.lock().unwrap().clone());
        });
        // mise à jour toutes les 10 secondes pendant que l'outil est ouvert
        if self.dernier.is_none_or(|d| d.elapsed() > Duration::from_secs(10)) {
            self.actualiser();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        let avions = self.avions.lock().unwrap().clone();
        let large = ui.available_width() > 760.0;
        let cote = if large { (ui.available_width() * 0.55).min(ui.available_height() - 20.0) } else { ui.available_width().min(420.0) }.max(260.0);
        let mut choisir: Option<String> = None;
        let radar = |ui: &mut egui::Ui| -> Option<String> {
            let (zone, rep) = ui.allocate_exact_size(Vec2::splat(cote), Sense::click());
            let p = ui.painter_at(zone);
            let c = zone.center();
            let r = cote / 2.0 - 14.0;
            p.circle_filled(c, r, Color32::from_rgb(10, 24, 18));
            for k in 1..=4 {
                p.circle_stroke(c, r * k as f32 / 4.0, Stroke::new(1.0_f32, Color32::from_rgb(30, 80, 50)));
                p.text(c + Vec2::new(4.0, -r * k as f32 / 4.0), Align2::LEFT_BOTTOM, format!("{:.0} km", self.rayon * k as f32 / 4.0), FontId::proportional(10.0), Color32::from_rgb(70, 140, 90));
            }
            for (t, a) in [("N", 0.0f32), ("E", 90.0), ("S", 180.0), ("O", 270.0)] {
                let d = Vec2::new(a.to_radians().sin(), -a.to_radians().cos());
                p.text(c + d * (r + 8.0), Align2::CENTER_CENTER, t, FontId::proportional(13.0), Color32::from_rgb(120, 220, 150));
            }
            p.circle_filled(c, 4.0, Color32::from_rgb(255, 120, 170));
            let mut plus_proche: Option<(f32, String)> = None;
            for a in &avions {
                let d = (a.distance / self.rayon as f64).min(1.0) as f32 * r;
                let az = (a.azimut as f32).to_radians();
                let q = c + Vec2::new(az.sin(), -az.cos()) * d;
                let cap = (a.cap as f32).to_radians();
                let avant = Vec2::new(cap.sin(), -cap.cos());
                let cote_v = Vec2::new(-avant.y, avant.x);
                let sel = self.choisi.as_deref() == Some(a.hex.as_str());
                let col = match a.altitude {
                    None => Color32::GRAY,
                    Some(h) if h < 3000.0 => Color32::from_rgb(255, 200, 80),
                    Some(h) if h < 8000.0 => Color32::from_rgb(120, 220, 255),
                    _ => Color32::WHITE,
                };
                p.add(egui::Shape::convex_polygon(vec![q + avant * 9.0, q - avant * 6.0 + cote_v * 6.0, q - avant * 3.0, q - avant * 6.0 - cote_v * 6.0], if sel { Color32::from_rgb(255, 120, 170) } else { col }, Stroke::NONE));
                if sel || a.distance < self.rayon as f64 * 0.35 {
                    p.text(q + Vec2::new(10.0, -8.0), Align2::LEFT_BOTTOM, if a.vol.is_empty() { &a.hex } else { &a.vol }, FontId::proportional(11.0), col);
                }
                if let Some(h) = rep.interact_pointer_pos() {
                    let dd = q.distance(h);
                    if dd < 20.0 && plus_proche.as_ref().is_none_or(|x| dd < x.0) {
                        plus_proche = Some((dd, a.hex.clone()));
                    }
                }
            }
            if rep.clicked() {
                plus_proche.map(|x| x.1)
            } else {
                None
            }
        };
        let liste = |ui: &mut egui::Ui| -> Option<String> {
            let mut choisir = None;
            egui::ScrollArea::vertical().id_salt("liste_avions").max_height(if large { cote } else { 300.0 }).show(ui, |ui| {
                if avions.is_empty() {
                    ui.weak("Aucun avion pour l'instant dans ce rayon.");
                }
                for a in &avions {
                    let titre = format!(
                        "{} {} · {} · {}",
                        if a.altitude.is_none() { "🛬" } else { "✈" },
                        if a.vol.is_empty() { a.immat.clone() } else { a.vol.clone() },
                        compagnie(&a.vol).unwrap_or(""),
                        a.altitude.map(|h| format!("{:.0} m", h)).unwrap_or_else(|| "au sol".into())
                    );
                    let r = ui.selectable_label(self.choisi.as_deref() == Some(a.hex.as_str()), titre);
                    if r.clicked() {
                        choisir = Some(a.hex.clone());
                    }
                }
            });
            choisir
        };
        if large {
            ui.horizontal_top(|ui| {
                choisir = radar(ui).or(ui.vertical(|ui| liste(ui)).inner);
            });
        } else {
            choisir = radar(ui);
            choisir = liste(ui).or(choisir);
        }
        if let Some(h) = choisir {
            if self.choisi.as_deref() != Some(h.as_str()) {
                self.choisi = Some(h.clone());
                *self.details.lock().unwrap() = None;
                if let Some(a) = avions.iter().find(|a| a.hex == h).cloned() {
                    let d = self.details.clone();
                    std::thread::spawn(move || {
                        let x = charger_details(&a);
                        *d.lock().unwrap() = Some((a.hex.clone(), x));
                    });
                }
            }
        }
        // fiche de l'avion choisi
        if let Some(a) = self.choisi.as_ref().and_then(|h| avions.iter().find(|a| &a.hex == h)).cloned() {
            ui.separator();
            let det = self.details.lock().unwrap().clone().filter(|d| d.0 == a.hex).map(|d| d.1);
            ui.horizontal_top(|ui| {
                if let Some((img, credit)) = det.as_ref().and_then(|d| d.photo.clone()) {
                    if self.photo.as_ref().is_none_or(|p| p.0 != a.hex) {
                        self.photo = Some((a.hex.clone(), ui.ctx().load_texture(format!("avion{}", a.hex), img, Default::default())));
                    }
                    if let Some((_, t)) = &self.photo {
                        ui.vertical(|ui| {
                            ui.add(egui::Image::new(t).max_width(240.0).corner_radius(6.0));
                            ui.weak(credit);
                        });
                    }
                }
                ui.vertical(|ui| {
                    let comp = det.as_ref().map(|d| d.compagnie.clone()).filter(|c| !c.is_empty()).or(compagnie(&a.vol).map(String::from)).unwrap_or_default();
                    ui.label(RichText::new(format!("✈ {} {}", if a.vol.is_empty() { &a.immat } else { &a.vol }, comp)).size(20.0).strong());
                    if let Some(d) = &det {
                        if !d.vol_iata.is_empty() {
                            ui.weak(format!("vol {}", d.vol_iata));
                        }
                        if !d.depart.is_empty() || !d.arrivee.is_empty() {
                            ui.label(RichText::new(format!("🛫 {}  →  🛬 {}", if d.depart.is_empty() { "?" } else { &d.depart }, if d.arrivee.is_empty() { "?" } else { &d.arrivee })).strong());
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.weak("recherche du trajet…");
                        });
                    }
                    ui.label(format!("Avion : {}{}", modele(&a.modele), if a.immat.is_empty() { String::new() } else { format!(" · immatriculation {}", a.immat) }));
                    match a.altitude {
                        Some(h) => {
                            let v = if a.vario > 2.0 { format!(" · ↗ monte ({:.0} m/s)", a.vario) } else if a.vario < -2.0 { format!(" · ↘ descend ({:.0} m/s)", -a.vario) } else { " · en palier".into() };
                            ui.label(format!("Altitude {:.0} m · vitesse {:.0} km/h{v}", h, a.vitesse));
                            let haut = hauteur_angulaire(h / 1000.0, a.distance);
                            ui.label(RichText::new(format!("👀 Regarde vers le {} ({:.0}°), {:.0}° au-dessus de l'horizon · à {:.0} km", direction(a.azimut), a.azimut, haut.max(0.0), a.distance)).color(Color32::from_rgb(120, 220, 150)));
                        }
                        None => {
                            ui.label("Au sol");
                        }
                    }
                });
            });
        }
        ui.weak("Données publiques ADS-B (adsb.lol), trajets adsbdb.com, photos planespotters.net. Les avions militaires ou privés ne sont pas tous visibles.");
    }
}

// ---------------------------------------------------------------------------------------------------
// 🌌 Aurores boréales
// ---------------------------------------------------------------------------------------------------

/// Grille OVATION (NOAA) : probabilité d'aurore au zénith, par degré de longitude et de latitude.
pub struct Ovation {
    pub grille: Vec<u8>, // 360 × 181
    pub heure: String,
}

pub fn lire_ovation(j: &serde_json::Value) -> Option<Ovation> {
    let mut g = vec![0u8; 360 * 181];
    for c in j["coordinates"].as_array()? {
        let (lon, lat, v) = (c[0].as_f64()? as i64, c[1].as_f64()? as i64, c[2].as_f64()?);
        if (0..360).contains(&lon) && (-90..=90).contains(&lat) {
            g[(lat + 90) as usize * 360 + lon as usize] = v.clamp(0.0, 100.0) as u8;
        }
    }
    Some(Ovation { grille: g, heure: j["Forecast Time"].as_str().unwrap_or("").to_string() })
}

impl Ovation {
    pub fn valeur(&self, lat: f64, lon: f64) -> u8 {
        let la = (lat.round() as i64).clamp(-90, 90);
        let lo = (lon.round() as i64).rem_euclid(360);
        self.grille[(la + 90) as usize * 360 + lo as usize]
    }
    /// Chance (0–100) de voir une aurore depuis ce lieu : l'aurore se voit aussi au-dessus de
    /// l'horizon, jusqu'à environ 9° de latitude plus près du pôle.
    pub fn chance(&self, lat: f64, lon: f64) -> f64 {
        let sens = if lat >= 0.0 { 1.0 } else { -1.0 };
        let mut best = 0.0f64;
        for dl in 0..=10 {
            let la = lat + sens * dl as f64;
            if la.abs() > 90.0 {
                break;
            }
            let poids = if dl <= 2 { 1.0 } else { (1.0 - (dl as f64 - 2.0) / 9.0).max(0.1) };
            let large = (12.0 / la.to_radians().cos().max(0.2)).min(40.0) as i64;
            for dlo in (-large..=large).step_by(2) {
                best = best.max(self.valeur(la, lon + dlo as f64) as f64 * poids);
            }
        }
        best.min(100.0)
    }
}

/// Indice Kp (0–9) nécessaire pour voir une aurore à cette latitude (approximation habituelle).
pub fn kp_necessaire(lat: f64) -> f64 {
    // l'ovale descend d'environ 2° de latitude par point de Kp ; vers 66° quand Kp = 0
    ((66.0 - lat.abs() - 4.0) / 2.0).clamp(0.0, 9.0)
}

/// Prévision Kp : (heure UTC « AAAA-MM-JJTHH:MM:SS », Kp, observé ?)
pub fn lire_kp(j: &serde_json::Value) -> Vec<(String, f64, bool)> {
    j.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            if let Some(o) = x.as_object() {
                Some((o.get("time_tag")?.as_str()?.to_string(), o.get("kp")?.as_f64()?, o.get("observed")?.as_str()? != "predicted"))
            } else {
                // ancien format : tableau de tableaux, la première ligne est l'en-tête
                let a = x.as_array()?;
                Some((a.first()?.as_str()?.to_string(), a.get(1)?.as_str()?.parse().ok()?, a.get(2)?.as_str()? != "predicted"))
            }
        })
        .collect()
}

#[derive(Clone, Default)]
pub struct Meteo {
    pub kp: Vec<(String, f64, bool)>,
    pub vent: Option<f64>,
    pub bz: Option<f64>,
    /// nuages (%) par heure UTC : (« AAAA-MM-JJTHH:MM », %)
    pub nuages: Vec<(String, f64)>,
    pub chance: f64,
    pub erreur: String,
}

fn charger_meteo(l: &Lieu) -> (Meteo, Option<Ovation>) {
    let mut m = Meteo::default();
    let ov = json("https://services.swpc.noaa.gov/json/ovation_aurora_latest.json").ok().and_then(|j| lire_ovation(&j));
    if let Some(o) = &ov {
        m.chance = o.chance(l.lat, l.lon);
    }
    match json("https://services.swpc.noaa.gov/products/noaa-planetary-k-index-forecast.json") {
        Ok(j) => m.kp = lire_kp(&j),
        Err(e) => m.erreur = e,
    }
    m.vent = json("https://services.swpc.noaa.gov/products/summary/solar-wind-speed.json").ok().and_then(|j| j[0]["proton_speed"].as_f64());
    m.bz = json("https://services.swpc.noaa.gov/products/summary/solar-wind-mag-field.json").ok().and_then(|j| j[0]["bz_gsm"].as_f64());
    if let Ok(j) = json(&format!("https://api.open-meteo.com/v1/forecast?latitude={:.3}&longitude={:.3}&hourly=cloud_cover&forecast_days=2&timezone=GMT", l.lat, l.lon)) {
        let t = j["hourly"]["time"].as_array().cloned().unwrap_or_default();
        let c = j["hourly"]["cloud_cover"].as_array().cloned().unwrap_or_default();
        m.nuages = t.iter().zip(&c).filter_map(|(a, b)| Some((a.as_str()?.to_string(), b.as_f64()?))).collect();
    }
    (m, ov)
}

/// Soleil sous l'horizon d'au moins 12° (nuit assez noire) à l'instant `unix`.
pub fn nuit_noire(unix: f64, lat: f64, lon: f64) -> bool {
    let jd = crate::espace::jour_julien(unix);
    let (ra, dec) = crate::espace::geocentrique(usize::MAX, jd);
    crate::espace::horizontal(ra, dec, jd, lat, lon).0 < -12.0
}

/// Verdict pour ce soir : (texte, couleur 0 = faible, 1 = possible, 2 = bonne).
pub fn verdict(chance: f64, kp_max: f64, kp_besoin: f64, nuages: Option<f64>) -> (String, u8) {
    let ciel_ok = nuages.is_none_or(|n| n < 60.0);
    let niveau = if chance >= 30.0 || kp_max >= kp_besoin + 1.0 {
        2
    } else if chance >= 8.0 || kp_max >= kp_besoin - 0.5 {
        1
    } else {
        0
    };
    let niveau = if ciel_ok { niveau } else { niveau.min(1) };
    let t = match (niveau, ciel_ok) {
        (2, _) => "🟢 Bonnes chances : sors loin des lumières et regarde vers le nord !",
        (1, true) => "🟡 Possible : à surveiller, surtout tard dans la nuit, vers le nord",
        (1, false) => "🟡 L'activité est là, mais les nuages risquent de tout cacher",
        _ => "⚪ Peu de chances ce soir depuis chez toi",
    };
    (t.to_string(), niveau)
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct ReglagesAurores {
    alerte: bool,
    derniere_alerte: i64,
}

impl Default for ReglagesAurores {
    fn default() -> Self {
        ReglagesAurores { alerte: false, derniere_alerte: 0 }
    }
}

/// Jours depuis 1970 → (année, mois, jour).
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let j = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, j)
}

fn maintenant() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub struct Aurores {
    lieu: Lieu,
    saisie: String,
    message: String,
    r: Arc<Mutex<ReglagesAurores>>,
    meteo: Arc<Mutex<Option<Meteo>>>,
    ovation: Arc<Mutex<Option<Ovation>>>,
    occupe: Arc<AtomicBool>,
    dernier: Option<Instant>,
    carte: Option<(String, egui::TextureHandle)>,
}

impl Aurores {
    pub fn new() -> Self {
        let a = Aurores { lieu: lieu(), saisie: String::new(), message: String::new(), r: Arc::new(Mutex::new(charger("aurores"))), meteo: Arc::default(), ovation: Arc::default(), occupe: Arc::default(), dernier: None, carte: None };
        // surveillance en fond (seulement si l'alerte est demandée) : un coup d'œil toutes les 30 min
        let r = a.r.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(90));
            if r.lock().unwrap().alerte {
                let l = lieu();
                let t = maintenant();
                // une alerte par nuit au plus, et seulement quand il fait nuit
                if nuit_noire(t, l.lat, l.lon) && (t as i64 - r.lock().unwrap().derniere_alerte) > 12 * 3600 {
                    let (m, _) = charger_meteo(&l);
                    let kp_now = m.kp.iter().rev().find(|x| x.2).map(|x| x.1).unwrap_or(0.0);
                    let nuages = m.nuages.iter().map(|x| x.1).next();
                    let (texte, niveau) = verdict(m.chance, kp_now, kp_necessaire(l.lat), nuages);
                    if niveau == 2 {
                        crate::systeme::notifier("🌌 Aurore boréale possible !", &format!("{texte} (chance {:.0} %, Kp {kp_now:.1})", m.chance));
                        let mut g = r.lock().unwrap();
                        g.derniere_alerte = t as i64;
                        enregistrer("aurores", &*g);
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(30 * 60 - 90));
        });
        a
    }
    fn actualiser(&mut self) {
        if self.occupe.swap(true, Relaxed) {
            return;
        }
        self.dernier = Some(Instant::now());
        let (l, me, ov, oc) = (self.lieu.clone(), self.meteo.clone(), self.ovation.clone(), self.occupe.clone());
        std::thread::spawn(move || {
            let (m, o) = charger_meteo(&l);
            *me.lock().unwrap() = Some(m);
            if o.is_some() {
                *ov.lock().unwrap() = o;
            }
            oc.store(false, Relaxed);
        });
    }
}

/// Carte de l'hémisphère vu du pôle, ovale coloré selon la probabilité.
fn image_ovale(o: &Ovation, nord: bool, cote: usize, lieu: (f64, f64)) -> egui::ColorImage {
    let mut px = vec![Color32::from_rgb(8, 12, 30); cote * cote];
    let c = cote as f64 / 2.0;
    let rmax = c - 2.0;
    for y in 0..cote {
        for x in 0..cote {
            let (dx, dy) = (x as f64 - c, y as f64 - c);
            let r = (dx * dx + dy * dy).sqrt();
            if r > rmax {
                px[y * cote + x] = Color32::TRANSPARENT;
                continue;
            }
            // du pôle (centre) à 40° de latitude (bord)
            let lat = 90.0 - r / rmax * 50.0;
            let lon = dx.atan2(-dy).to_degrees();
            let v = o.valeur(if nord { lat } else { -lat }, lon) as f32 / 100.0;
            let terre = ((lat * 3.0).round() as i64 % 10 == 0) as u8 as f32 * 0.15;
            let base = [10.0 + terre * 60.0, 16.0 + terre * 60.0, 40.0 + terre * 60.0];
            let g = (v * 3.0).min(1.0);
            px[y * cote + x] = Color32::from_rgb((base[0] + g * 40.0) as u8, (base[1] + g * 230.0).min(255.0) as u8, (base[2] + g * 90.0).min(255.0) as u8);
        }
    }
    // le lieu
    let (la, lo) = lieu;
    let r = (90.0 - la.abs()) / 50.0 * rmax;
    if r < rmax {
        let a = lo.to_radians();
        let (px0, py0) = ((c + r * a.sin()) as i64, (c - r * a.cos()) as i64);
        for dy in -4..=4i64 {
            for dx in -4..=4i64 {
                if dx * dx + dy * dy <= 16 {
                    let (x, y) = (px0 + dx, py0 + dy);
                    if x >= 0 && y >= 0 && (x as usize) < cote && (y as usize) < cote {
                        px[y as usize * cote + x as usize] = Color32::from_rgb(255, 110, 170);
                    }
                }
            }
        }
    }
    egui::ColorImage { size: [cote, cote], pixels: px }
}

impl Outil for Aurores {
    fn nom(&self) -> &'static str {
        "🌌 Aurores boréales"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("🌌 Aurores boréales et météo de l'espace");
            if choisir_lieu(ui, &mut self.lieu, &mut self.saisie, &mut self.message) {
                self.dernier = None;
                self.carte = None;
            }
            ui.label(&self.message);
        });
        if self.dernier.is_none_or(|d| d.elapsed() > Duration::from_secs(15 * 60)) {
            self.actualiser();
        }
        let m = self.meteo.lock().unwrap().clone();
        let Some(m) = m else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Je regarde ce qui se passe sur le Soleil…");
            });
            ui.ctx().request_repaint_after(Duration::from_millis(300));
            return;
        };
        let lat = self.lieu.lat;
        let besoin = kp_necessaire(lat);
        let t = maintenant();
        // ce soir et cette nuit : les 18 prochaines heures, quand il fait noir
        let fenetre: Vec<(String, f64, bool)> = m.kp.iter().filter(|x| !x.2).take(6).cloned().collect();
        let kp_max = fenetre.iter().map(|x| x.1).fold(m.kp.iter().rev().find(|x| x.2).map(|x| x.1).unwrap_or(0.0), f64::max);
        let heures_noires: Vec<f64> = (0..36).map(|h| t + h as f64 * 1800.0).filter(|u| nuit_noire(*u, lat, self.lieu.lon)).collect();
        let nuages_nuit: Option<f64> = {
            // moyenne des nuages pendant les heures noires à venir
            let v: Vec<f64> = heures_noires.iter().filter_map(|u| {
                let local = civil((*u as i64).div_euclid(86400));
                let h = ((*u as i64).rem_euclid(86400)) / 3600;
                let cle = format!("{:04}-{:02}-{:02}T{h:02}:00", local.0, local.1, local.2);
                m.nuages.iter().find(|x| x.0 == cle).map(|x| x.1)
            }).collect();
            (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
        };
        let (texte, niveau) = verdict(m.chance, kp_max, besoin, nuages_nuit);
        let couleur = [Color32::from_gray(170), Color32::from_rgb(250, 200, 70), Color32::from_rgb(90, 230, 130)][niveau as usize];
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(RichText::new(texte).size(19.0).strong().color(couleur));
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Probabilité près de chez toi maintenant : {:.0} %", m.chance));
                ui.label(format!("· Kp attendu : jusqu'à {kp_max:.1} (il en faut environ {besoin:.0} à ta latitude)"));
                match nuages_nuit {
                    Some(n) => {
                        ui.label(format!("· ☁ nuages cette nuit : {n:.0} %"));
                    }
                    None if heures_noires.is_empty() => {
                        ui.label("· ☀ pas de vraie nuit dans les prochaines heures");
                    }
                    None => {}
                }
            });
            ui.horizontal_wrapped(|ui| {
                if let Some(v) = m.vent {
                    ui.label(format!("🌬 Vent solaire : {v:.0} km/s{}", if v > 600.0 { " (rapide !)" } else { "" }));
                }
                if let Some(b) = m.bz {
                    ui.label(format!("🧲 Bz : {b:+.0} nT{}", if b <= -8.0 { " (très favorable)" } else if b < 0.0 { " (favorable)" } else { "" })).on_hover_text("Quand Bz est négatif, le champ magnétique du Soleil « s'accroche » à celui de la Terre : les aurores sont plus fortes.");
                }
            });
        });
        let large = ui.available_width() > 760.0;
        let kp_graph = |ui: &mut egui::Ui| {
            ui.label(RichText::new("Indice Kp (activité magnétique), heures en UTC").strong());
            let v: Vec<(String, f64, bool)> = m.kp.iter().rev().take(24).rev().cloned().collect();
            let (zone, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(520.0), 150.0), Sense::hover());
            let p = ui.painter_at(zone);
            p.rect_filled(zone, 4.0, ui.visuals().extreme_bg_color);
            let l = zone.width() / v.len().max(1) as f32;
            let yb = zone.bottom() - 16.0;
            let hk = (zone.height() - 24.0) / 9.0;
            p.line_segment([Pos2::new(zone.left(), yb - besoin as f32 * hk), Pos2::new(zone.right(), yb - besoin as f32 * hk)], Stroke::new(1.0_f32, Color32::from_rgb(255, 110, 170)));
            p.text(Pos2::new(zone.right() - 4.0, yb - besoin as f32 * hk - 2.0), Align2::RIGHT_BOTTOM, "seuil chez toi", FontId::proportional(10.0), Color32::from_rgb(255, 110, 170));
            for (k, (h, kp, obs)) in v.iter().enumerate() {
                let x = zone.left() + k as f32 * l;
                let col = if *kp >= 7.0 { Color32::from_rgb(230, 60, 60) } else if *kp >= 5.0 { Color32::from_rgb(240, 150, 50) } else if *kp >= 4.0 { Color32::from_rgb(230, 210, 60) } else { Color32::from_rgb(80, 190, 110) };
                let r = Rect::from_min_max(Pos2::new(x + 1.0, yb - *kp as f32 * hk), Pos2::new(x + l - 1.0, yb));
                p.rect_filled(r, 1.0, if *obs { col } else { col.gamma_multiply(0.55) });
                if k % 4 == 0 {
                    p.text(Pos2::new(x, zone.bottom() - 2.0), Align2::LEFT_BOTTOM, h.get(5..13).unwrap_or("").replace('T', " ") + "h", FontId::proportional(9.0), ui.visuals().weak_text_color());
                }
            }
            ui.weak("Couleurs vives : mesuré · couleurs pâles : prévu.");
        };
        let mut carte = |ui: &mut egui::Ui| {
            let ov = self.ovation.lock().unwrap();
            if let Some(o) = ov.as_ref() {
                if self.carte.as_ref().is_none_or(|c| c.0 != o.heure) {
                    let img = image_ovale(o, lat >= 0.0, 260, (lat, self.lieu.lon));
                    self.carte = Some((o.heure.clone(), ui.ctx().load_texture("ovale", img, Default::default())));
                }
                if let Some((_, t)) = &self.carte {
                    ui.label(RichText::new("L'ovale d'aurore en ce moment (vu du pôle)").strong());
                    ui.image(t);
                    ui.weak("Le point rose, c'est toi. Plus c'est vert, plus il y a d'aurores.");
                }
            }
        };
        if large {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| kp_graph(ui));
                ui.vertical(|ui| carte(ui));
            });
        } else {
            kp_graph(ui);
            carte(ui);
        }
        ui.horizontal_wrapped(|ui| {
            let mut r = self.r.lock().unwrap();
            if ui.checkbox(&mut r.alerte, "🔔 Me prévenir quand une aurore est visible de chez moi (la nuit)").changed() {
                enregistrer("aurores", &*r);
            }
            drop(r);
            if ui.button("🔄 Actualiser").clicked() {
                self.dernier = None;
            }
            if self.occupe.load(Relaxed) {
                ui.spinner();
            }
        });
        ui.weak("Données : NOAA Space Weather Prediction Center (OVATION, Kp, vent solaire) et Open-Meteo (nuages). En France, il faut souvent un Kp de 6 à 8, loin des lumières de la ville.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculs() {
        let (d, c) = distance_cap(48.857, 2.352, 51.5074, -0.1278); // Paris → Londres
        assert!((d - 344.0).abs() < 5.0, "{d}");
        assert!((c - 330.0).abs() < 5.0, "{c}");
        assert!(hauteur_angulaire(10.0, 10.0) > 44.0);
        assert!(hauteur_angulaire(10.0, 400.0) < 0.0); // sous l'horizon : la Terre est ronde
        assert_eq!(direction(350.0), "nord");
        assert_eq!(direction(95.0), "est");
        assert_eq!(compagnie("AFR412"), Some("Air France"));
        assert_eq!(modele("A359"), "Airbus A350-900");
        assert_eq!(modele("ZZZZ"), "ZZZZ");
        assert!(kp_necessaire(48.8) > 6.0 && kp_necessaire(48.8) < 8.0);
        assert!(kp_necessaire(69.0) < 1.0);
        let (_, n) = verdict(50.0, 3.0, 7.0, Some(10.0));
        assert_eq!(n, 2);
        let (_, n) = verdict(50.0, 3.0, 7.0, Some(95.0));
        assert_eq!(n, 1); // nuages
        let (_, n) = verdict(0.0, 2.0, 7.0, None);
        assert_eq!(n, 0);
        // grille : une aurore à 58° de latitude se voit depuis 50°
        let mut g = vec![0u8; 360 * 181];
        g[(58 + 90) * 360 + 2] = 60;
        let o = Ovation { grille: g, heure: String::new() };
        assert!(o.chance(50.0, 2.0) > 10.0);
        assert_eq!(o.chance(30.0, 2.0), 0.0);
    }

    /// Lecture de vraies réponses enregistrées : DONNEES_CIEL=dossier
    #[test]
    fn donnees_reelles() {
        let Ok(d) = std::env::var("DONNEES_CIEL") else { return };
        let lire = |f: &str| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(format!("{d}/{f}")).unwrap()).unwrap() };
        let av = lire_avions(&lire("adsb.json"), 48.85, 2.35);
        println!("{} avions, le plus proche : {:?}", av.len(), av.first());
        assert!(!av.is_empty() && av[0].distance <= av[av.len() - 1].distance);
        let r = lire_route(&lire("route.json"));
        println!("{r:?}");
        assert!(r.depart.contains("Paris") && r.arrivee.contains("Buenos"));
        let o = lire_ovation(&lire("ovation.json")).unwrap();
        println!("chance Paris {:.1} %, Tromsø {:.1} %", o.chance(48.85, 2.35), o.chance(69.65, 18.96));
        let k = lire_kp(&lire("kp.json"));
        println!("{} valeurs de Kp, dernière {:?}", k.len(), k.last());
        assert!(k.len() > 10);
    }
}
