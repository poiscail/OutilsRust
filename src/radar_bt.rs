//! 📡 Radar Bluetooth : les appareils Bluetooth autour de toi (écouteurs, montres, téléphones, télés,
//! voitures…) deviennent des vaisseaux sur un écran radar. La distance vient de la force du signal ;
//! la direction, elle, est inventée (le Bluetooth ne la donne pas). Marche vers un vaisseau : si le
//! signal monte, tu chauffes.
use crate::outil::{Cat, Outil};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct Vu {
    nom: String,
    rssi: f32,
    /// Signal il y a quelques secondes (pour « il se rapproche »).
    rssi_avant: f32,
    premier: Instant,
    dernier: Instant,
    mesures: u32,
}

static APPAREILS: Mutex<Option<HashMap<String, Vu>>> = Mutex::new(None);
static ETAT: Mutex<String> = Mutex::new(String::new());

/// Une annonce Bluetooth reçue (adresse, nom éventuel, force du signal en dBm).
pub fn noter(id: &str, nom: &str, rssi: i32) {
    if rssi == 0 || rssi < -110 {
        return;
    }
    let mut g = APPAREILS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    let maint = Instant::now();
    let e = m.entry(id.to_string()).or_insert(Vu { nom: String::new(), rssi: rssi as f32, rssi_avant: rssi as f32, premier: maint, dernier: maint, mesures: 0 });
    if !nom.trim().is_empty() {
        e.nom = nom.trim().to_string();
    }
    // signal lissé : il saute beaucoup d'une annonce à l'autre
    e.rssi = e.rssi * 0.7 + rssi as f32 * 0.3;
    e.rssi_avant = e.rssi_avant * 0.97 + e.rssi * 0.03;
    e.dernier = maint;
    e.mesures += 1;
}

fn etat(t: &str) {
    *ETAT.lock().unwrap_or_else(|e| e.into_inner()) = t.to_string();
}

/// Distance approchée en mètres (modèle simple : -59 dBm à 1 m, murs et corps compris).
fn distance(rssi: f32) -> f32 {
    10f32.powf((-59.0 - rssi) / 25.0).clamp(0.2, 60.0)
}

/// Genre d'appareil deviné d'après son nom : (emoji, genre, couleur).
fn genre(nom: &str) -> (&'static str, &'static str, Color32) {
    let n = nom.to_lowercase();
    let a = |l: &[&str]| l.iter().any(|x| n.contains(x));
    if a(&["buds", "airpods", "jbl", "headphone", "casque", "ecouteur", "écouteur", "sony wh", "sony wf", "bose", "beats", "soundcore", "earbud", "freebuds"]) {
        ("🎧", "Écouteurs ou casque", Color32::from_rgb(120, 200, 255))
    } else if a(&["watch", "band", "montre", "fitbit", "garmin", "amazfit", "mi smart"]) {
        ("⌚", "Montre ou bracelet", Color32::from_rgb(255, 200, 80))
    } else if a(&["iphone", "galaxy", "pixel", "redmi", "xiaomi", "oneplus", "phone", "oppo", "huawei", "honor", "moto"]) {
        ("📱", "Téléphone", Color32::from_rgb(120, 255, 150))
    } else if a(&["tv", "bravia", "chromecast", "fire", "roku", "[tv]", "samsung q", "lg webos"]) {
        ("📺", "Télé ou boîtier", Color32::from_rgb(200, 140, 255))
    } else if a(&["car", "voiture", "renault", "peugeot", "citroen", "tesla", "vw ", "toyota", "bmw", "audi", "kia", "hyundai"]) {
        ("🚗", "Voiture", Color32::from_rgb(255, 120, 120))
    } else if a(&["mouse", "souris", "keyboard", "clavier", "mx ", "logi"]) {
        ("🖱", "Souris ou clavier", Color32::from_rgb(220, 220, 220))
    } else if a(&["speaker", "enceinte", "boom", "flip", "charge", "sonos", "echo", "home"]) {
        ("🔊", "Enceinte", Color32::from_rgb(255, 160, 200))
    } else if a(&["controller", "manette", "xbox", "dualsense", "dualshock", "pro controller", "joy-con"]) {
        ("🎮", "Manette", Color32::from_rgb(160, 255, 220))
    } else if a(&["tile", "airtag", "smarttag", "chipolo", "tag"]) {
        ("🏷", "Balise anti-perte", Color32::from_rgb(255, 230, 150))
    } else if nom.is_empty() {
        ("❔", "Appareil sans nom", Color32::from_rgb(150, 160, 170))
    } else {
        ("🛸", "Autre appareil", Color32::from_rgb(180, 220, 160))
    }
}

/// Un nombre stable tiré de l'adresse (pour la direction inventée).
fn hachage(id: &str) -> u64 {
    id.bytes().fold(1469598103934665603u64, |a, b| (a ^ b as u64).wrapping_mul(1099511628211))
}

// ---------------------------------------------------------------------------------------------------
// Écoute du Bluetooth selon le système
// ---------------------------------------------------------------------------------------------------

#[cfg(windows)]
fn ecouter() {
    use windows::Devices::Bluetooth::Advertisement::*;
    use windows::Foundation::TypedEventHandler;
    std::thread::spawn(|| {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let r = (|| -> windows::core::Result<BluetoothLEAdvertisementWatcher> {
            let w = BluetoothLEAdvertisementWatcher::new()?;
            w.SetScanningMode(BluetoothLEScanningMode::Active)?;
            w.Received(&TypedEventHandler::new(|_, a: &Option<BluetoothLEAdvertisementReceivedEventArgs>| {
                if let Some(a) = a {
                    let id = format!("{:012X}", a.BluetoothAddress()?);
                    let nom = a.Advertisement().and_then(|x| x.LocalName()).map(|h| h.to_string()).unwrap_or_default();
                    noter(&id, &nom, a.RawSignalStrengthInDBm()? as i32);
                }
                Ok(())
            }))?;
            w.Start()?;
            Ok(w)
        })();
        match r {
            Ok(w) => {
                etat("🟢 Écoute en cours");
                loop {
                    std::thread::sleep(Duration::from_secs(5));
                    // le système arrête parfois l'écoute (Bluetooth coupé) : on relance
                    if w.Status().map(|s| s != BluetoothLEAdvertisementWatcherStatus::Started).unwrap_or(true) {
                        if w.Start().is_ok() {
                            etat("🟢 Écoute en cours");
                        } else {
                            etat("🔴 Le Bluetooth est coupé ou absent sur ce PC.");
                        }
                    }
                }
            }
            Err(e) => etat(&format!("🔴 Bluetooth indisponible : {}", e.message())),
        }
    });
}

#[cfg(all(not(windows), not(target_os = "android")))]
fn ecouter() {
    use std::io::BufRead;
    std::thread::spawn(|| loop {
        let enfant = std::process::Command::new("bluetoothctl").args(["--timeout", "30", "scan", "on"]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn();
        let Ok(mut enfant) = enfant else {
            etat("🔴 Il faut le programme « bluetoothctl » (paquet bluez).");
            std::thread::sleep(Duration::from_secs(30));
            continue;
        };
        etat("🟢 Écoute en cours (bluetoothctl)");
        let mut noms: HashMap<String, String> = HashMap::new();
        if let Some(s) = enfant.stdout.take() {
            for l in std::io::BufReader::new(s).lines().map_while(Result::ok) {
                // « [NEW] Device AA:BB:… Nom » ou « [CHG] Device AA:BB:… RSSI: 0xffffffb5 (-75) »
                let l = l.split(']').skip(1).collect::<Vec<_>>().join("]");
                let mut p = l.trim().splitn(3, ' ');
                if p.next() != Some("Device") {
                    continue;
                }
                let (Some(id), reste) = (p.next(), p.next().unwrap_or("")) else { continue };
                if let Some(r) = reste.strip_prefix("RSSI: ") {
                    let v = r.rsplit('(').next().unwrap_or(r).trim_end_matches(')').trim();
                    if let Ok(v) = v.parse::<i32>() {
                        noter(id, noms.get(id).map(String::as_str).unwrap_or(""), v);
                    }
                } else if !reste.contains(':') || reste.starts_with("Name: ") {
                    let nom = reste.trim_start_matches("Name: ").to_string();
                    if nom.replace('-', ":") != id {
                        noms.insert(id.to_string(), nom);
                    }
                }
            }
        }
        let ok = enfant.wait().map(|s| s.success()).unwrap_or(false);
        if !ok {
            etat("🔴 Le Bluetooth est coupé ou absent.");
            std::thread::sleep(Duration::from_secs(10));
        }
    });
}

#[cfg(target_os = "android")]
fn ecouter() {}

// ---------------------------------------------------------------------------------------------------
// L'outil
// ---------------------------------------------------------------------------------------------------

pub struct RadarBt {
    angle: f32,
    tic: Instant,
    choisi: Option<String>,
    portee: f32,
    /// Sur téléphone : fonction qui relève les appareils vus (sinon un fil d'écoute s'en charge).
    sonde: Option<fn() -> Result<Vec<(String, String, i32)>, String>>,
    sonde_tic: Instant,
    lance: bool,
}

impl RadarBt {
    pub fn new() -> Self {
        RadarBt { angle: 0.0, tic: Instant::now(), choisi: None, portee: 15.0, sonde: None, sonde_tic: Instant::now(), lance: false }
    }

    /// Version téléphone : les appareils viennent de `sonde`.
    pub fn avec_sonde(sonde: fn() -> Result<Vec<(String, String, i32)>, String>) -> Self {
        RadarBt { sonde: Some(sonde), lance: true, ..Self::new() }
    }
}

impl Outil for RadarBt {
    fn nom(&self) -> &'static str {
        "📡 Radar Bluetooth"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if !self.lance {
            self.lance = true;
            etat("⏳ Démarrage de l'écoute…");
            ecouter();
        }
        if let Some(s) = self.sonde {
            if self.sonde_tic.elapsed() > Duration::from_millis(700) {
                self.sonde_tic = Instant::now();
                match s() {
                    Ok(l) => {
                        for (id, nom, rssi) in l {
                            noter(&id, &nom, rssi);
                        }
                        etat("🟢 Écoute en cours");
                    }
                    Err(e) => etat(&format!("🔴 {e}")),
                }
            }
        }
        let dt = self.tic.elapsed().as_secs_f32().min(0.1);
        self.tic = Instant::now();
        self.angle = (self.angle + dt * 1.6).rem_euclid(std::f32::consts::TAU);
        // appareils récents (oubliés après 40 s sans nouvelles)
        let liste: Vec<(String, Vu)> = {
            let mut g = APPAREILS.lock().unwrap_or_else(|e| e.into_inner());
            let m = g.get_or_insert_with(HashMap::new);
            m.retain(|_, v| v.dernier.elapsed() < Duration::from_secs(40));
            let mut l: Vec<(String, Vu)> = m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            l.sort_by(|a, b| b.1.rssi.total_cmp(&a.1.rssi));
            l
        };
        ui.horizontal_wrapped(|ui| {
            ui.heading("Radar Bluetooth");
            ui.label(ETAT.lock().map(|e| e.clone()).unwrap_or_default());
            ui.weak(format!("· {} appareil(s)", liste.len()));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Portée");
            for (m, t) in [(5.0, "5 m"), (15.0, "15 m"), (40.0, "40 m")] {
                if ui.selectable_label(self.portee == m, t).clicked() {
                    self.portee = m;
                }
            }
        });
        ui.weak("La distance vient de la force du signal (à peu près). La direction est inventée : marche et regarde si le signal monte !");
        let w = ui.available_width();
        let cote = w.min(ui.available_height() - 150.0).clamp(220.0, 560.0);
        ui.horizontal(|ui| {
            ui.add_space(((w - cote) / 2.0).max(0.0));
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(cote), egui::Sense::click());
            let p = ui.painter_at(rect);
            let c = rect.center();
            let rayon = cote / 2.0 - 4.0;
            let vert = Color32::from_rgb(60, 230, 120);
            p.circle_filled(c, rayon, Color32::from_rgb(6, 24, 14));
            for k in 1..=4 {
                p.circle_stroke(c, rayon * k as f32 / 4.0, Stroke::new(1.0_f32, vert.gamma_multiply(0.35)));
                p.text(c + Vec2::new(4.0, -rayon * k as f32 / 4.0), egui::Align2::LEFT_BOTTOM, format!("{:.0} m", self.portee * (k as f32 / 4.0).powi(2)), egui::FontId::proportional(10.0), vert.gamma_multiply(0.6));
            }
            p.line_segment([c - Vec2::X * rayon, c + Vec2::X * rayon], Stroke::new(1.0_f32, vert.gamma_multiply(0.25)));
            p.line_segment([c - Vec2::Y * rayon, c + Vec2::Y * rayon], Stroke::new(1.0_f32, vert.gamma_multiply(0.25)));
            // balayage avec traînée
            for k in 0..24 {
                let a = self.angle - k as f32 * 0.03;
                p.line_segment([c, c + Vec2::angled(a) * rayon], Stroke::new(3.0_f32, vert.gamma_multiply(0.5 * (1.0 - k as f32 / 24.0))));
            }
            p.circle_filled(c, 5.0, Color32::WHITE);
            p.text(c + Vec2::new(0.0, 8.0), egui::Align2::CENTER_TOP, "toi", egui::FontId::proportional(10.0), Color32::WHITE);
            let mut clic: Option<String> = None;
            let souris = r.clicked().then(|| r.interact_pointer_pos()).flatten();
            for (id, v) in &liste {
                let d = distance(v.rssi);
                let a = (hachage(id) % 3600) as f32 / 3600.0 * std::f32::consts::TAU;
                // échelle en racine : les appareils tout proches ne s'entassent pas au centre
                let loin = (d / self.portee).sqrt().min(1.05);
                let pt: Pos2 = c + Vec2::angled(a) * rayon * loin;
                // le vaisseau brille quand le balayage passe dessus
                let ecart = (self.angle - a).rem_euclid(std::f32::consts::TAU);
                let eclat = (1.0 - ecart / 1.5).max(0.0);
                let (emoji, _, col) = genre(&v.nom);
                let age = v.dernier.elapsed().as_secs_f32();
                let alpha = (1.0 - age / 40.0).clamp(0.25, 1.0);
                let choisi = self.choisi.as_deref() == Some(id.as_str());
                p.circle_filled(pt, 11.0 + eclat * 6.0, col.gamma_multiply(0.15 + eclat * 0.35));
                if choisi {
                    p.circle_stroke(pt, 16.0, Stroke::new(2.0_f32, Color32::WHITE));
                }
                p.text(pt, egui::Align2::CENTER_CENTER, emoji, egui::FontId::proportional(18.0), Color32::WHITE.gamma_multiply(alpha));
                if loin > 1.0 {
                    p.text(pt + Vec2::new(0.0, 12.0), egui::Align2::CENTER_TOP, "plus loin", egui::FontId::proportional(9.0), col);
                } else if cote > 320.0 && !v.nom.is_empty() {
                    p.text(pt + Vec2::new(0.0, 12.0), egui::Align2::CENTER_TOP, v.nom.chars().take(14).collect::<String>(), egui::FontId::proportional(10.0), col.gamma_multiply(alpha));
                }
                if let Some(s) = souris {
                    if s.distance(pt) < 18.0 {
                        clic = Some(id.clone());
                    }
                }
            }
            if clic.is_some() {
                self.choisi = clic;
            }
        });
        // fiche de l'appareil choisi
        if let Some((id, v)) = self.choisi.as_ref().and_then(|c| liste.iter().find(|x| &x.0 == c)) {
            let (emoji, g, col) = genre(&v.nom);
            let tendance = v.rssi - v.rssi_avant;
            let chaleur = if tendance > 2.0 { "🔥 Tu chauffes, il se rapproche !" } else if tendance < -2.0 { "🧊 Tu refroidis, il s'éloigne." } else { "😐 Ni plus près, ni plus loin." };
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{emoji} {}", if v.nom.is_empty() { "Sans nom" } else { &v.nom })).size(18.0).strong().color(col));
                    ui.label(g);
                });
                ui.label(format!("Signal {:.0} dBm · environ {:.1} m · vu depuis {} s · {} annonces · {}", v.rssi, distance(v.rssi), v.premier.elapsed().as_secs(), v.mesures, id));
                ui.label(RichText::new(chaleur).strong());
            });
        }
        egui::ScrollArea::vertical().max_height(ui.available_height() - 4.0).show(ui, |ui| {
            for (id, v) in &liste {
                let (emoji, g, col) = genre(&v.nom);
                let t = format!("{emoji} {}  ·  {:.1} m  ·  {g}", if v.nom.is_empty() { id.as_str() } else { v.nom.as_str() }, distance(v.rssi));
                if ui.selectable_label(self.choisi.as_deref() == Some(id.as_str()), RichText::new(t).color(col)).clicked() {
                    self.choisi = Some(id.clone());
                }
            }
            if liste.is_empty() {
                ui.weak("Aucun appareil pour l'instant. Vérifie que le Bluetooth est allumé ; les appareils se montrent en quelques secondes.");
            }
        });
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}
