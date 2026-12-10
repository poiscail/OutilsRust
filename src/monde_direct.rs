//! Le monde en direct :
//! * 📹 Webcams du monde : plages, villes, volcans, stations de ski… et tes propres webcams (image rafraîchie) ;
//! * 🌠 Image de l'espace du jour (NASA, « Astronomy Picture of the Day »), traduite en français, en fond d'écran ;
//! * 📡 Antennes 4G et 5G autour de toi (données publiques de l'ANFR, sinon OpenStreetMap).
use crate::ciel_direct::{choisir_lieu, direction, distance_cap, lieu, Lieu};
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).user_agent("Outils (application de bureau ; github.com/poiscail/OutilsRust)").build()
}

fn ouvrir_lien(ui: &egui::Ui, url: &str) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}

fn encoder(s: &str) -> String {
    let mut r = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => r.push(b as char),
            b' ' => r.push('+'),
            _ => r.push_str(&format!("%{b:02X}")),
        }
    }
    r
}

/// Traduction en français (service public de Google Traduction, sans clé).
pub fn en_francais(texte: &str) -> Option<String> {
    let r = agent().post("https://translate.googleapis.com/translate_a/single").query("client", "gtx").query("sl", "en").query("tl", "fr").query("dt", "t").send_form(&[("q", texte)]).ok()?;
    let v: serde_json::Value = r.into_json().ok()?;
    let mut s = String::new();
    for x in v.get(0)?.as_array()? {
        s.push_str(x.get(0)?.as_str()?);
    }
    (!s.is_empty()).then_some(s)
}

fn charger_image(url: &str) -> Result<image::RgbaImage, String> {
    let r = agent().get(url).call().map_err(|e| e.to_string())?;
    let mut b = vec![];
    std::io::Read::read_to_end(&mut r.into_reader().take(25_000_000), &mut b).map_err(|e| e.to_string())?;
    image::load_from_memory(&b).map(|i| i.to_rgba8()).map_err(|e| e.to_string())
}

use std::io::Read as _;

fn texture(ctx: &egui::Context, nom: &str, img: &image::RgbaImage) -> egui::TextureHandle {
    ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
}

// ===================================================================================================
// 📹 Webcams du monde
// ===================================================================================================

/// (nom, catégorie, pays, latitude, longitude, mots pour trouver le direct)
pub const WEBCAMS: &[(&str, &str, &str, f64, f64, &str)] = &[
    ("Tour Eiffel", "🏙 Villes", "🇫🇷 Paris", 48.858, 2.294, "tour eiffel paris live cam"),
    ("Times Square", "🏙 Villes", "🇺🇸 New York", 40.758, -73.985, "times square live cam"),
    ("Shibuya Crossing", "🏙 Villes", "🇯🇵 Tokyo", 35.659, 139.700, "shibuya crossing live camera"),
    ("Venise, Grand Canal", "🏙 Villes", "🇮🇹 Venise", 45.438, 12.335, "venice grand canal live webcam"),
    ("Abbey Road", "🏙 Villes", "🇬🇧 Londres", 51.532, -0.178, "abbey road crossing live webcam"),
    ("Dubrovnik", "🏙 Villes", "🇭🇷 Croatie", 42.641, 18.108, "dubrovnik live webcam"),
    ("Copacabana", "🏖 Plages", "🇧🇷 Rio", -22.971, -43.182, "copacabana beach live cam"),
    ("Waikiki", "🏖 Plages", "🇺🇸 Hawaï", 21.276, -157.827, "waikiki beach live cam"),
    ("Biarritz, la Grande Plage", "🏖 Plages", "🇫🇷 Pays basque", 43.484, -1.558, "biarritz webcam live"),
    ("Bondi Beach", "🏖 Plages", "🇦🇺 Sydney", -33.891, 151.277, "bondi beach live cam"),
    ("Nice, promenade des Anglais", "🏖 Plages", "🇫🇷 Côte d'Azur", 43.695, 7.265, "nice promenade des anglais webcam live"),
    ("Etna", "🌋 Volcans", "🇮🇹 Sicile", 37.751, 14.993, "etna live webcam"),
    ("Kīlauea", "🌋 Volcans", "🇺🇸 Hawaï", 19.421, -155.287, "kilauea volcano live cam usgs"),
    ("Islande, Reykjanes", "🌋 Volcans", "🇮🇸 Islande", 63.89, -22.27, "iceland volcano live webcam reykjanes"),
    ("Piton de la Fournaise", "🌋 Volcans", "🇫🇷 La Réunion", -21.244, 55.708, "piton de la fournaise webcam live"),
    ("Chamonix, Mont-Blanc", "⛷ Montagne et ski", "🇫🇷 Alpes", 45.923, 6.869, "chamonix mont blanc webcam live"),
    ("Zermatt, Cervin", "⛷ Montagne et ski", "🇨🇭 Suisse", 46.020, 7.749, "zermatt matterhorn live webcam"),
    ("Val Thorens", "⛷ Montagne et ski", "🇫🇷 Alpes", 45.298, 6.580, "val thorens webcam live"),
    ("Pic du Midi", "⛷ Montagne et ski", "🇫🇷 Pyrénées", 42.936, 0.142, "pic du midi webcam"),
    ("Aurores en Laponie", "🦌 Nature et animaux", "🇫🇮 Finlande", 68.0, 27.0, "northern lights live cam lapland"),
    ("Ours de Katmai", "🦌 Nature et animaux", "🇺🇸 Alaska", 58.55, -155.78, "explore katmai bear cam live"),
    ("Point d'eau africain", "🦌 Nature et animaux", "🇿🇦 Afrique du Sud", -24.0, 31.5, "african wildlife waterhole live cam"),
    ("Aquarium, récif de corail", "🦌 Nature et animaux", "🌊 Océan", 21.0, -157.0, "coral reef live cam"),
    ("Station spatiale (ISS)", "🚀 Espace", "🛰 En orbite", 0.0, 0.0, "nasa iss live earth view"),
    ("Aéroport de Nice", "✈ Transports", "🇫🇷 Côte d'Azur", 43.658, 7.215, "nice airport live webcam"),
    ("Port de Rotterdam", "✈ Transports", "🇳🇱 Pays-Bas", 51.95, 4.14, "port of rotterdam live webcam ships"),
];

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct WebcamPerso {
    pub nom: String,
    pub image: String,
    pub page: String,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct ReglagesWebcams {
    favoris: Vec<String>,
    perso: Vec<WebcamPerso>,
    rafraichir: u64,
}

pub struct Webcams {
    r: ReglagesWebcams,
    categorie: String,
    images: Arc<Mutex<Vec<(usize, Result<image::RgbaImage, String>)>>>,
    textures: Vec<Option<egui::TextureHandle>>,
    erreurs: Vec<String>,
    derniere: Option<Instant>,
    saisie: WebcamPerso,
    lieu: Lieu,
}

impl Webcams {
    pub fn new() -> Self {
        let mut r: ReglagesWebcams = charger("webcams");
        if r.rafraichir == 0 {
            r.rafraichir = 60;
        }
        Webcams { r, categorie: "⭐ Favoris".into(), images: Arc::default(), textures: vec![], erreurs: vec![], derniere: None, saisie: WebcamPerso::default(), lieu: lieu() }
    }

    fn rafraichir(&mut self) {
        self.derniere = Some(Instant::now());
        let urls: Vec<(usize, String)> = self.r.perso.iter().enumerate().filter(|(_, w)| !w.image.trim().is_empty()).map(|(k, w)| (k, w.image.trim().to_string())).collect();
        let dest = self.images.clone();
        std::thread::spawn(move || {
            for (k, u) in urls {
                // contourne le cache des webcams qui gardent la même adresse
                let sep = if u.contains('?') { '&' } else { '?' };
                let r = charger_image(&format!("{u}{sep}t={}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)));
                dest.lock().unwrap().push((k, r));
            }
        });
    }
}

/// Carte des webcams autour d'un point (Windy) et recherche du direct (YouTube).
pub fn lien_carte(lat: f64, lon: f64) -> String {
    format!("https://www.windy.com/-Webcams/webcams?{lat:.3},{lon:.3},11")
}

pub fn lien_direct(mots: &str) -> String {
    format!("https://www.youtube.com/results?search_query={}&sp=EgJAAQ%253D%253D", encoder(mots))
}

impl Outil for Webcams {
    fn nom(&self) -> &'static str {
        "📹 Webcams du monde"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        // images reçues
        for (k, r) in self.images.lock().unwrap().drain(..) {
            if self.textures.len() <= k {
                self.textures.resize(k + 1, None);
                self.erreurs.resize(k + 1, String::new());
            }
            match r {
                Ok(i) => {
                    self.textures[k] = Some(texture(ui.ctx(), &format!("webcam{k}"), &i));
                    self.erreurs[k].clear();
                }
                Err(e) => self.erreurs[k] = e,
            }
        }
        if !self.r.perso.is_empty() && self.derniere.map_or(true, |d| d.elapsed() > Duration::from_secs(self.r.rafraichir)) {
            self.rafraichir();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        let mut cats: Vec<&str> = vec!["⭐ Favoris", "📍 Près de chez moi", "🖼 Mes webcams"];
        for w in WEBCAMS {
            if !cats.contains(&w.1) {
                cats.push(w.1);
            }
        }
        ui.horizontal_wrapped(|ui| {
            for c in cats {
                if ui.selectable_label(self.categorie == c, RichText::new(c).size(15.0)).clicked() {
                    self.categorie = c.to_string();
                }
            }
        });
        ui.separator();
        match self.categorie.as_str() {
            "📍 Près de chez moi" => {
                let mut saisie = String::new();
                let mut msg = String::new();
                ui.horizontal(|ui| {
                    if choisir_lieu(ui, &mut self.lieu, &mut saisie, &mut msg) {
                        self.lieu = lieu();
                    }
                });
                ui.label("Toutes les webcams autour de chez toi, sur une carte :");
                if ui.button(RichText::new(format!("🗺 Voir les webcams autour de {}", self.lieu.nom)).size(16.0)).clicked() {
                    ouvrir_lien(ui, &lien_carte(self.lieu.lat, self.lieu.lon));
                }
                if ui.button(format!("▶ Chercher les directs vidéo de {}", self.lieu.nom)).clicked() {
                    ouvrir_lien(ui, &lien_direct(&format!("{} webcam live", self.lieu.nom)));
                }
            }
            "🖼 Mes webcams" => {
                ui.weak("Beaucoup de webcams (stations de ski, offices de tourisme, ports) publient une image fixe mise à jour toutes les minutes. Colle son adresse (clic droit sur l'image → « Copier l'adresse de l'image ») : Outils l'affiche et la rafraîchit tout seul.");
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.saisie.nom).hint_text("nom").desired_width(130.0));
                    ui.add(egui::TextEdit::singleline(&mut self.saisie.image).hint_text("adresse de l'image (https://…jpg)").desired_width(300.0));
                    ui.add(egui::TextEdit::singleline(&mut self.saisie.page).hint_text("page du direct (facultatif)").desired_width(200.0));
                    if ui.button("➕ Ajouter").clicked() && self.saisie.image.starts_with("http") {
                        if self.saisie.nom.trim().is_empty() {
                            self.saisie.nom = format!("Webcam {}", self.r.perso.len() + 1);
                        }
                        self.r.perso.push(std::mem::take(&mut self.saisie));
                        enregistrer("webcams", &self.r);
                        self.rafraichir();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Rafraîchir toutes les");
                    if ui.add(egui::DragValue::new(&mut self.r.rafraichir).range(10..=3600).suffix(" s")).changed() {
                        enregistrer("webcams", &self.r);
                    }
                    if ui.button("🔄 Maintenant").clicked() {
                        self.rafraichir();
                    }
                });
                let mut enlever = None;
                let larg = ((ui.available_width() - 20.0) / 2.0).max(220.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (k, w) in self.r.perso.iter().enumerate() {
                            ui.vertical(|ui| {
                                ui.set_width(larg);
                                ui.horizontal_wrapped(|ui| {
                                    ui.strong(&w.nom);
                                    if !w.page.is_empty() && ui.small_button("▶ direct").clicked() {
                                        ouvrir_lien(ui, &w.page);
                                    }
                                    if ui.small_button("🗑").clicked() {
                                        enlever = Some(k);
                                    }
                                });
                                match self.textures.get(k).and_then(|t| t.clone()) {
                                    Some(t) => {
                                        let s = t.size_vec2();
                                        ui.add(egui::Image::new(&t).fit_to_exact_size(Vec2::new(larg, larg * s.y / s.x.max(1.0))));
                                    }
                                    None => {
                                        let e = self.erreurs.get(k).cloned().unwrap_or_default();
                                        ui.weak(if e.is_empty() { "⏳ chargement…".to_string() } else { format!("❌ {e}") });
                                    }
                                }
                            });
                        }
                    });
                });
                if let Some(k) = enlever {
                    self.r.perso.remove(k);
                    self.textures.clear();
                    self.erreurs.clear();
                    enregistrer("webcams", &self.r);
                    self.rafraichir();
                }
            }
            cat => {
                let liste: Vec<&(&str, &str, &str, f64, f64, &str)> = WEBCAMS.iter().filter(|w| if cat == "⭐ Favoris" { self.r.favoris.iter().any(|f| f == w.0) } else { w.1 == cat }).collect();
                if liste.is_empty() {
                    ui.label("Pas encore de favoris : clique sur ☆ à côté d'une webcam pour la retrouver ici.");
                }
                ui.weak("▶ ouvre les directs vidéo de cet endroit, 🗺 la carte des webcams autour.");
                egui::Grid::new("webcams").striped(true).num_columns(4).show(ui, |ui| {
                    for w in liste {
                        let fav = self.r.favoris.iter().any(|f| f == w.0);
                        if ui.button(if fav { "⭐" } else { "☆" }).clicked() {
                            if fav {
                                self.r.favoris.retain(|f| f != w.0);
                            } else {
                                self.r.favoris.push(w.0.to_string());
                            }
                            enregistrer("webcams", &self.r);
                        }
                        ui.label(RichText::new(w.0).size(16.0).strong());
                        ui.label(w.2);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("▶ Direct").clicked() {
                                ouvrir_lien(ui, &lien_direct(w.5));
                            }
                            if w.3 != 0.0 && ui.button("🗺 Autour").clicked() {
                                ouvrir_lien(ui, &lien_carte(w.3, w.4));
                            }
                        });
                        ui.end_row();
                    }
                });
            }
        }
    }
}

// ===================================================================================================
// 🌠 Image de l'espace du jour
// ===================================================================================================

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Apod {
    pub date: String,
    pub titre: String,
    pub texte: String,
    pub texte_fr: String,
    pub titre_fr: String,
    pub url: String,
    pub hd: String,
    pub video: bool,
    pub credit: String,
}

pub fn lire_apod(j: &serde_json::Value) -> Option<Apod> {
    let s = |k: &str| j[k].as_str().unwrap_or("").trim().to_string();
    let video = s("media_type") == "video";
    let url = if video { s("thumbnail_url") } else { s("url") };
    Some(Apod { date: s("date"), titre: s("title"), texte: s("explanation"), url, hd: if video { s("url") } else { s("hdurl") }, video, credit: s("copyright").replace('\n', " "), ..Default::default() })
}

/// Date AAAA-MM-JJ, `decalage` jours avant aujourd'hui (heure de la NASA ≈ UTC−5).
pub fn date_apod(decalage: i64) -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - 5 * 3600;
    let z = t.div_euclid(86400) - decalage + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let j = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{a:04}-{m:02}-{j:02}")
}

type ResultatApod = Result<(Apod, Option<image::RgbaImage>), String>;

pub struct ImageEspace {
    decalage: i64,
    cache: Vec<Apod>,
    actuel: Option<Apod>,
    image: Option<image::RgbaImage>,
    tex: Option<egui::TextureHandle>,
    recu: Arc<Mutex<Option<ResultatApod>>>,
    en_cours: bool,
    message: String,
    cle: String,
    francais: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct ReglagesApod {
    cle: String,
    anglais: bool,
}

impl ImageEspace {
    pub fn new() -> Self {
        let r: ReglagesApod = charger("apod_reglages");
        let mut s = ImageEspace { decalage: 0, cache: charger("apod_cache"), actuel: None, image: None, tex: None, recu: Arc::default(), en_cours: false, message: String::new(), cle: r.cle, francais: !r.anglais };
        s.cache.truncate(60);
        s
    }

    fn charger(&mut self) {
        let date = date_apod(self.decalage);
        let deja = self.cache.iter().find(|a| a.date == date).cloned();
        let cle = if self.cle.trim().is_empty() { "DEMO_KEY".to_string() } else { self.cle.trim().to_string() };
        let dest = self.recu.clone();
        self.en_cours = true;
        self.message.clear();
        std::thread::spawn(move || {
            let r = (|| -> ResultatApod {
                let mut a = match deja {
                    Some(a) => a,
                    None => {
                        let j: serde_json::Value = agent().get("https://api.nasa.gov/planetary/apod").query("api_key", &cle).query("date", &date).query("thumbs", "true").call().map_err(|e| match e {
                            ureq::Error::Status(429, _) => "La NASA limite les visites sans clé : réessaie dans une heure, ou mets ta clé gratuite (api.nasa.gov).".to_string(),
                            ureq::Error::Status(400, _) | ureq::Error::Status(404, _) => "Pas encore d'image pour ce jour (la NASA la publie vers 6 h, heure de Paris).".to_string(),
                            e => e.to_string(),
                        })?.into_json().map_err(|e| e.to_string())?;
                        lire_apod(&j).ok_or("réponse illisible")?
                    }
                };
                if a.texte_fr.is_empty() {
                    a.texte_fr = en_francais(&a.texte).unwrap_or_default();
                    a.titre_fr = en_francais(&a.titre).unwrap_or_default();
                }
                let img = if a.url.is_empty() { None } else { charger_image(&a.url).ok() };
                Ok((a, img))
            })();
            *dest.lock().unwrap() = Some(r);
        });
    }
}

impl Outil for ImageEspace {
    fn nom(&self) -> &'static str {
        "🌠 Image de l'espace du jour"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.actuel.is_none() && !self.en_cours && self.message.is_empty() {
            self.charger();
        }
        if let Some(r) = self.recu.lock().unwrap().take() {
            self.en_cours = false;
            match r {
                Ok((a, img)) => {
                    if !self.cache.iter().any(|c| c.date == a.date) {
                        self.cache.insert(0, a.clone());
                        self.cache.truncate(60);
                        enregistrer("apod_cache", &self.cache);
                    }
                    self.tex = img.as_ref().map(|i| texture(ui.ctx(), "apod", i));
                    self.image = img;
                    self.actuel = Some(a);
                }
                Err(e) => self.message = e,
            }
        }
        if self.en_cours {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("◀ Veille").clicked() {
                self.decalage += 1;
                self.charger();
            }
            ui.label(RichText::new(date_apod(self.decalage)).size(16.0).strong());
            if ui.add_enabled(self.decalage > 0, egui::Button::new("Lendemain ▶")).clicked() {
                self.decalage -= 1;
                self.charger();
            }
            if self.decalage > 0 && ui.button("Aujourd'hui").clicked() {
                self.decalage = 0;
                self.charger();
            }
            if ui.button("🎲 Un jour au hasard").clicked() {
                self.decalage = crate::outil::hasard(365 * 20) as i64;
                self.charger();
            }
            ui.checkbox(&mut self.francais, "en français");
            if self.en_cours {
                ui.spinner();
            }
        });
        if !self.message.is_empty() {
            ui.colored_label(ROSE, &self.message);
            ui.horizontal(|ui| {
                ui.label("Ta clé NASA (facultative) :");
                if ui.add(egui::TextEdit::singleline(&mut self.cle).desired_width(260.0)).changed() {
                    enregistrer("apod_reglages", &ReglagesApod { cle: self.cle.clone(), anglais: !self.francais });
                }
                ui.hyperlink_to("obtenir une clé gratuite", "https://api.nasa.gov/");
            });
        }
        let Some(a) = self.actuel.clone() else { return };
        let titre = if self.francais && !a.titre_fr.is_empty() { &a.titre_fr } else { &a.titre };
        ui.label(RichText::new(titre).size(22.0).strong().color(OR));
        if !a.credit.is_empty() {
            ui.weak(format!("© {}", a.credit));
        }
        ui.horizontal_wrapped(|ui| {
            if a.video {
                if ui.button("▶ Voir la vidéo").clicked() {
                    ouvrir_lien(ui, &a.hd);
                }
            } else {
                if let Some(img) = &self.image {
                    if ui.button("💾 Enregistrer l'image").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Image", &["jpg", "png"]).set_file_name(format!("espace_{}.png", a.date)).save_file() {
                            self.message = img.save(&p).map(|_| String::new()).unwrap_or_else(|e| e.to_string());
                        }
                    }
                    #[cfg(not(target_os = "android"))]
                    if ui.button("🖥 Mettre en fond d'écran").clicked() {
                        let p = crate::outil::racine().join("image_espace.png");
                        let _ = std::fs::create_dir_all(crate::outil::racine());
                        // l'image en haute définition si possible
                        let hd = if a.hd.is_empty() { None } else { charger_image(&a.hd).ok() };
                        let r = hd.as_ref().unwrap_or(img).save(&p);
                        self.message = match r {
                            Ok(_) => fond_ecran(&p),
                            Err(e) => e.to_string(),
                        };
                    }
                }
                if !a.hd.is_empty() && ui.button("🔍 Haute définition").clicked() {
                    ouvrir_lien(ui, &a.hd);
                }
            }
            if ui.button("🌐 Page de la NASA").clicked() {
                let d = a.date.replace('-', "");
                ouvrir_lien(ui, &format!("https://apod.nasa.gov/apod/ap{}.html", d.get(2..).unwrap_or("")));
            }
        });
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(t) = &self.tex {
                let s = t.size_vec2();
                let w = ui.available_width().min(1000.0);
                let hmax = 520.0;
                let e = (w / s.x).min(hmax / s.y);
                ui.add(egui::Image::new(t).fit_to_exact_size(s * e));
            }
            let texte = if self.francais && !a.texte_fr.is_empty() { &a.texte_fr } else { &a.texte };
            ui.label(RichText::new(texte).size(15.0));
        });
    }
}

#[cfg(not(target_os = "android"))]
fn fond_ecran(p: &std::path::Path) -> String {
    #[cfg(windows)]
    {
        crate::systeme::fond_bureau(p);
        return "✅ C'est ton nouveau fond d'écran".into();
    }
    #[cfg(not(windows))]
    {
        let uri = format!("file://{}", p.display());
        let ok = ["picture-uri", "picture-uri-dark"].iter().all(|k| std::process::Command::new("gsettings").args(["set", "org.gnome.desktop.background", k, &uri]).status().is_ok_and(|s| s.success()));
        if ok { "✅ C'est ton nouveau fond d'écran".into() } else { format!("Image enregistrée : {}", p.display()) }
    }
}

// ===================================================================================================
// 📡 Antennes 4G et 5G
// ===================================================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Antenne {
    pub operateur: String,
    pub generations: Vec<String>,
    pub lat: f64,
    pub lon: f64,
    pub support: String,
    pub adresse: String,
    pub hauteur: Option<f64>,
}

/// Lit les enregistrements de l'observatoire de l'ANFR (API OpenDataSoft) et les regroupe par site.
pub fn lire_anfr(j: &serde_json::Value) -> Vec<Antenne> {
    let mut v: Vec<Antenne> = vec![];
    let liste = j["results"].as_array().or_else(|| j["records"].as_array()).cloned().unwrap_or_default();
    for r in liste {
        let r = if r.get("fields").is_some() { r["fields"].clone() } else { r };
        let txt = |cles: &[&str]| cles.iter().find_map(|k| r[*k].as_str().map(|s| s.trim().to_string())).unwrap_or_default();
        let (lat, lon) = match (&r["coordonnees"], &r["geo_point_2d"]) {
            (c, _) if c["lat"].is_number() => (c["lat"].as_f64().unwrap(), c["lon"].as_f64().unwrap()),
            (c, _) if c.is_array() => (c[0].as_f64().unwrap_or(0.0), c[1].as_f64().unwrap_or(0.0)),
            (_, g) if g["lat"].is_number() => (g["lat"].as_f64().unwrap(), g["lon"].as_f64().unwrap()),
            _ => continue,
        };
        let operateur = txt(&["adm_lb_nom", "operateur", "exploitant"]);
        let mut gen = txt(&["generation", "emr_lb_systeme", "technologie"]);
        if gen.contains("NR") || gen.contains("5G") {
            gen = "5G".into();
        } else if gen.contains("LTE") || gen.contains("4G") {
            gen = "4G".into();
        } else if gen.contains("UMTS") || gen.contains("3G") {
            gen = "3G".into();
        } else if gen.contains("GSM") || gen.contains("2G") {
            gen = "2G".into();
        }
        let support = txt(&["nat_lb_nom", "support", "sup_lb_nature"]);
        let adresse = [txt(&["adr_lb_lieu", "adresse"]), txt(&["adr_lb_add1"]), txt(&["com_lb", "commune", "nom_com"])].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        let hauteur = r["sup_nm_haut"].as_f64().or_else(|| r["hauteur"].as_f64());
        match v.iter_mut().find(|a| a.operateur == operateur && (a.lat - lat).abs() < 1e-5 && (a.lon - lon).abs() < 1e-5) {
            Some(a) => {
                if !gen.is_empty() && !a.generations.contains(&gen) {
                    a.generations.push(gen);
                    a.generations.sort();
                }
            }
            None => v.push(Antenne { operateur, generations: if gen.is_empty() { vec![] } else { vec![gen] }, lat, lon, support, adresse, hauteur }),
        }
    }
    v
}

/// Lit une réponse Overpass (OpenStreetMap) : pylônes et antennes de téléphonie.
pub fn lire_osm(j: &serde_json::Value) -> Vec<Antenne> {
    j["elements"].as_array().map(|l| l.iter().filter_map(|e| {
        let t = &e["tags"];
        let lat = e["lat"].as_f64().or_else(|| e["center"]["lat"].as_f64())?;
        let lon = e["lon"].as_f64().or_else(|| e["center"]["lon"].as_f64())?;
        let s = |k: &str| t[k].as_str().unwrap_or("").to_string();
        Some(Antenne { operateur: if s("operator").is_empty() { "?".into() } else { s("operator") }, generations: vec![], lat, lon, support: if s("tower:type").is_empty() { s("man_made") } else { s("tower:type") }, adresse: String::new(), hauteur: s("height").trim_end_matches(" m").parse().ok() })
    }).collect()).unwrap_or_default()
}

pub fn couleur_operateur(o: &str) -> Color32 {
    let o = o.to_lowercase();
    if o.contains("orange") {
        Color32::from_rgb(255, 121, 0)
    } else if o.contains("sfr") {
        Color32::from_rgb(226, 0, 26)
    } else if o.contains("bouygues") {
        Color32::from_rgb(0, 156, 222)
    } else if o.contains("free") {
        Color32::from_rgb(205, 205, 205)
    } else {
        Color32::from_rgb(170, 140, 220)
    }
}

type ResultatAntennes = Result<(Vec<Antenne>, &'static str), String>;

pub struct Antennes {
    lieu: Lieu,
    saisie: String,
    message: String,
    rayon_km: f64,
    liste: Vec<Antenne>,
    source: &'static str,
    recu: Arc<Mutex<Option<ResultatAntennes>>>,
    en_cours: bool,
    filtre_gen: Option<&'static str>,
    filtre_op: Option<String>,
    choisie: Option<usize>,
}

impl Antennes {
    pub fn new() -> Self {
        Antennes { lieu: lieu(), saisie: String::new(), message: String::new(), rayon_km: 2.0, liste: vec![], source: "", recu: Arc::default(), en_cours: false, filtre_gen: None, filtre_op: None, choisie: None }
    }

    fn chercher(&mut self) {
        let (lat, lon, km) = (self.lieu.lat, self.lieu.lon, self.rayon_km);
        let dest = self.recu.clone();
        self.en_cours = true;
        self.message.clear();
        std::thread::spawn(move || {
            let anfr = (|| -> Result<Vec<Antenne>, String> {
                let w = format!("within_distance(coordonnees, geom'POINT({lon} {lat})', {km}km)");
                let j: serde_json::Value = agent().get("https://data.anfr.fr/api/explore/v2.1/catalog/datasets/observatoire_2g_3g_4g/records").query("where", &w).query("limit", "100").call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
                Ok(lire_anfr(&j))
            })();
            let r = match anfr {
                Ok(v) if !v.is_empty() => Ok((v, "ANFR (observatoire des antennes)")),
                _ => {
                    let m = (km * 1000.0) as u32;
                    let q = format!("[out:json][timeout:25];(node(around:{m},{lat},{lon})[\"communication:mobile_phone\"=\"yes\"];node(around:{m},{lat},{lon})[\"tower:type\"=\"communication\"];way(around:{m},{lat},{lon})[\"tower:type\"=\"communication\"];);out center;");
                    agent().post("https://overpass-api.de/api/interpreter").send_form(&[("data", &q)]).map_err(|e| e.to_string()).and_then(|r| r.into_json::<serde_json::Value>().map_err(|e| e.to_string())).map(|j| (lire_osm(&j), "OpenStreetMap (sans les générations 4G/5G)"))
                }
            };
            *dest.lock().unwrap() = Some(r);
        });
    }
}

impl Outil for Antennes {
    fn nom(&self) -> &'static str {
        "📡 Antennes 4G et 5G"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if let Some(r) = self.recu.lock().unwrap().take() {
            self.en_cours = false;
            match r {
                Ok((mut v, s)) => {
                    let (la, lo) = (self.lieu.lat, self.lieu.lon);
                    v.sort_by(|a, b| distance_cap(la, lo, a.lat, a.lon).0.total_cmp(&distance_cap(la, lo, b.lat, b.lon).0));
                    self.liste = v;
                    self.source = s;
                    self.choisie = None;
                    if self.liste.is_empty() {
                        self.message = "Aucune antenne trouvée dans ce rayon.".into();
                    }
                }
                Err(e) => self.message = format!("Pas de réponse ({e})."),
            }
        }
        if self.en_cours {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        ui.horizontal_wrapped(|ui| {
            if choisir_lieu(ui, &mut self.lieu, &mut self.saisie, &mut self.message) {
                self.chercher();
            }
            crate::outil::curseur(ui, egui::Slider::new(&mut self.rayon_km, 0.5..=10.0).text("km autour").step_by(0.5));
            if ui.button(RichText::new("📡 Chercher les antennes").size(16.0)).clicked() {
                self.chercher();
            }
            if self.en_cours {
                ui.spinner();
            }
        });
        if !self.message.is_empty() {
            ui.colored_label(ROSE, &self.message);
        }
        if self.liste.is_empty() {
            ui.weak("Les antennes-relais de téléphonie autour de toi : opérateur, 4G ou 5G, distance et direction. Pratique pour savoir où placer ta box 4G/5G ou comprendre pourquoi ça capte mal.");
            return;
        }
        let ops: Vec<String> = {
            let mut o: Vec<String> = self.liste.iter().map(|a| a.operateur.clone()).collect();
            o.sort();
            o.dedup();
            o
        };
        ui.horizontal_wrapped(|ui| {
            for g in [None, Some("4G"), Some("5G")] {
                if ui.selectable_label(self.filtre_gen == g, g.unwrap_or("Toutes")).clicked() {
                    self.filtre_gen = g;
                }
            }
            ui.separator();
            if ui.selectable_label(self.filtre_op.is_none(), "Tous les opérateurs").clicked() {
                self.filtre_op = None;
            }
            for o in &ops {
                if ui.selectable_label(self.filtre_op.as_ref() == Some(o), RichText::new(o).color(couleur_operateur(o))).clicked() {
                    self.filtre_op = Some(o.clone());
                }
            }
            ui.weak(format!("source : {}", self.source));
        });
        let (la, lo) = (self.lieu.lat, self.lieu.lon);
        let visibles: Vec<usize> = (0..self.liste.len()).filter(|k| {
            let a = &self.liste[*k];
            self.filtre_gen.is_none_or(|g| a.generations.iter().any(|x| x == g)) && self.filtre_op.as_ref().is_none_or(|o| &a.operateur == o)
        }).collect();
        // la plus proche par opérateur
        ui.horizontal_wrapped(|ui| {
            for o in &ops {
                if let Some(a) = visibles.iter().map(|k| &self.liste[*k]).find(|a| &a.operateur == o) {
                    let (d, cap) = distance_cap(la, lo, a.lat, a.lon);
                    ui.label(RichText::new(format!("{o} : {} m vers {}", (d * 1000.0).round(), direction(cap))).color(couleur_operateur(o)));
                }
            }
        });
        // radar à gauche et liste à droite ; l'un sous l'autre sur un écran étroit (téléphone)
        let etroit = ui.available_width() < 600.0;
        let disposition = if etroit { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
        ui.with_layout(disposition, |ui| {
            let cote = if etroit { ui.available_width().min(420.0) } else { (ui.available_height() - 4.0).min(ui.available_width() * 0.55).max(240.0) };
            let (r, p) = ui.allocate_painter(Vec2::splat(cote), Sense::click());
            let c = r.rect.center();
            let ray = cote / 2.0 - 8.0;
            p.circle_filled(c, ray, Color32::from_rgb(15, 30, 25));
            for k in 1..=4 {
                p.circle_stroke(c, ray * k as f32 / 4.0, Stroke::new(1.0f32, Color32::from_rgb(40, 90, 60)));
                p.text(c + Vec2::new(4.0, -ray * k as f32 / 4.0), Align2::LEFT_BOTTOM, format!("{:.1} km", self.rayon_km * k as f64 / 4.0), FontId::proportional(10.0), Color32::from_rgb(80, 150, 100));
            }
            p.text(c - Vec2::new(0.0, ray - 4.0), Align2::CENTER_TOP, "N", FontId::proportional(14.0), ROSE);
            p.circle_filled(c, 5.0, Color32::WHITE);
            let mut clic = None;
            for k in &visibles {
                let a = &self.liste[*k];
                let (d, cap) = distance_cap(la, lo, a.lat, a.lon);
                let q = c + Vec2::angled((cap as f32 - 90.0).to_radians()) * (d / self.rayon_km) as f32 * ray;
                let cinq = a.generations.iter().any(|g| g == "5G");
                p.circle_filled(q, if cinq { 6.0 } else { 4.5 }, couleur_operateur(&a.operateur));
                if cinq {
                    p.circle_stroke(q, 9.0, Stroke::new(1.5f32, OR));
                }
                if self.choisie == Some(*k) {
                    p.circle_stroke(q, 12.0, Stroke::new(2.0f32, Color32::WHITE));
                }
                if r.clicked() && r.interact_pointer_pos().is_some_and(|m| (m - q).length() < 10.0) {
                    clic = Some(*k);
                }
            }
            if clic.is_some() {
                self.choisie = clic;
            }
            // liste
            egui::ScrollArea::vertical().id_salt("antennes").show(ui, |ui| {
                for k in visibles.iter().take(80) {
                    let a = &self.liste[*k];
                    let (d, cap) = distance_cap(la, lo, a.lat, a.lon);
                    let t = format!("{:>5} m {} · {} {}{}", (d * 1000.0).round(), direction(cap), a.operateur, if a.generations.is_empty() { String::new() } else { a.generations.join(" ") }, a.hauteur.map(|h| format!(" · {h:.0} m de haut")).unwrap_or_default());
                    let rep = ui.selectable_label(self.choisie == Some(*k), RichText::new(t).color(couleur_operateur(&a.operateur)));
                    if rep.clicked() {
                        self.choisie = Some(*k);
                    }
                    if self.choisie == Some(*k) {
                        if !a.support.is_empty() || !a.adresse.is_empty() {
                            ui.weak(format!("{} {}", a.support, a.adresse));
                        }
                        if ui.small_button("🗺 Voir sur la carte").clicked() {
                            ouvrir_lien(ui, &format!("https://www.openstreetmap.org/?mlat={:.5}&mlon={:.5}#map=17/{:.5}/{:.5}", a.lat, a.lon, a.lat, a.lon));
                        }
                    }
                }
            });
        });
        let _ = VERT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apod() {
        let j = serde_json::json!({"date": "2026-11-28", "title": "M31", "explanation": "A galaxy.", "url": "https://apod.nasa.gov/a.jpg", "hdurl": "https://apod.nasa.gov/a_big.jpg", "media_type": "image", "copyright": "\nJean\n"});
        let a = lire_apod(&j).unwrap();
        assert_eq!(a.hd, "https://apod.nasa.gov/a_big.jpg");
        assert!(!a.video);
        assert_eq!(a.credit.trim(), "Jean");
        assert_eq!(date_apod(0).len(), 10);
        assert_ne!(date_apod(0), date_apod(1));
    }

    #[test]
    fn antennes() {
        let j = serde_json::json!({"results": [
            {"adm_lb_nom": "ORANGE", "emr_lb_systeme": "LTE 800", "generation": "4G", "coordonnees": {"lat": 48.86, "lon": 2.35}, "nat_lb_nom": "Pylône"},
            {"adm_lb_nom": "ORANGE", "emr_lb_systeme": "5G NR 3500", "generation": "5G", "coordonnees": {"lat": 48.86, "lon": 2.35}},
            {"adm_lb_nom": "FREE MOBILE", "generation": "4G", "coordonnees": {"lat": 48.87, "lon": 2.36}}
        ]});
        let v = lire_anfr(&j);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].generations, vec!["4G", "5G"]);
        let o = serde_json::json!({"elements": [{"type": "node", "lat": 48.0, "lon": 2.0, "tags": {"operator": "SFR", "tower:type": "communication", "height": "30"}}]});
        let v = lire_osm(&o);
        assert_eq!(v[0].hauteur, Some(30.0));
        assert_eq!(couleur_operateur("Bouygues Telecom"), Color32::from_rgb(0, 156, 222));
    }

    #[test]
    fn liens() {
        assert!(lien_direct("tour eiffel").contains("tour+eiffel"));
        assert!(lien_carte(48.8, 2.3).contains("48.800,2.300"));
        assert!(WEBCAMS.len() >= 20);
    }
}
