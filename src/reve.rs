//! 🌙 Le PC qui rêve : chaque nuit, ton PC « rêve » de ce que tu as fait dans la journée (photos,
//! musiques, documents, téléchargements, outils ouverts). Il en tire une image de rêve et un petit récit,
//! gardés dans un carnet de rêves.
use crate::outil::{chemin, charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Vec2};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const W: u32 = 480;
const H: u32 = 300;

/// Ce que le PC a « vu » de ta journée.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Journee {
    photos: u32,
    musiques: u32,
    videos: u32,
    documents: u32,
    telecharges: u32,
    jeux: u32,
    outils: Vec<String>,
    /// Heure (0-23) où tu as le plus touché à tes fichiers.
    heure: u32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Reve {
    date: String,
    graine: u64,
    j: Journee,
    texte: String,
}

/// Petit générateur pseudo-aléatoire : le même rêve revient toujours avec la même graine.
struct Alea(u64);

impl Alea {
    fn n(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self) -> f32 {
        (self.n() % 10_000) as f32 / 10_000.0
    }
    fn choix<'a>(&mut self, l: &[&'a str]) -> &'a str {
        l[(self.n() % l.len() as u64) as usize]
    }
}

fn dossiers() -> Vec<(PathBuf, bool)> {
    let maison = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).map(PathBuf::from).unwrap_or_default();
    let mut v: Vec<(PathBuf, bool)> = ["Documents", "Desktop", "Bureau", "Pictures", "Images", "Music", "Musique", "Videos", "Vidéos"].iter().map(|d| (maison.join(d), false)).collect();
    v.push((maison.join("Downloads"), true));
    v.push((maison.join("Téléchargements"), true));
    for d in ["/sdcard/DCIM", "/sdcard/Pictures", "/sdcard/Music", "/sdcard/Documents"] {
        v.push((PathBuf::from(d), false));
    }
    v.push((PathBuf::from("/sdcard/Download"), true));
    v
}

/// Regarde les fichiers touchés ces dernières 24 heures (sur 3 niveaux de dossiers au plus).
pub fn observer() -> Journee {
    let mut j = Journee::default();
    let mut heures = [0u32; 24];
    let limite = SystemTime::now() - Duration::from_secs(86_400);
    fn parcourir(d: &std::path::Path, prof: u32, f: &mut dyn FnMut(&std::path::Path, SystemTime)) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if prof < 3 && !e.file_name().to_string_lossy().starts_with('.') {
                    parcourir(&p, prof + 1, f);
                }
            } else if let Ok(t) = m.modified() {
                f(&p, t);
            }
        }
    }
    let maintenant = SystemTime::now();
    let h_maint = crate::minecraft::horodatage_iso().get(11..13).and_then(|x| x.parse::<i64>().ok()).unwrap_or(12);
    let mut vus = 0u32;
    for (d, telechargement) in dossiers() {
        parcourir(&d, 0, &mut |p, t| {
            vus += 1;
            if t < limite || vus > 30_000 {
                return;
            }
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            match ext.as_str() {
                "jpg" | "jpeg" | "png" | "heic" | "webp" | "gif" | "bmp" => j.photos += 1,
                "mp3" | "flac" | "ogg" | "wav" | "m4a" | "aac" => j.musiques += 1,
                "mp4" | "mkv" | "avi" | "mov" | "webm" => j.videos += 1,
                "pdf" | "doc" | "docx" | "odt" | "txt" | "md" | "xlsx" | "ods" | "pptx" => j.documents += 1,
                "exe" | "msi" | "apk" | "jar" | "mcworld" | "mrpack" => j.jeux += 1,
                _ => {}
            }
            if telechargement {
                j.telecharges += 1;
            }
            // heure locale approximative : l'écart avec maintenant, reporté sur l'horloge actuelle
            let il_y_a = maintenant.duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
            heures[(h_maint - (il_y_a / 3600) as i64).rem_euclid(24) as usize] += 1;
        });
    }
    j.heure = (0..24).max_by_key(|h| heures[*h as usize]).unwrap_or(12);
    // outils d'Outils ouverts aujourd'hui (le PC garde ces statistiques)
    let jour = crate::minecraft::horodatage_iso();
    let jm = format!("{}/{}", jour.get(8..10).unwrap_or(""), jour.get(5..7).unwrap_or(""));
    if let Ok(s) = std::fs::read_to_string(chemin("utilisation")) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
            let mut l: Vec<(String, u64)> = v["outils"].as_object().into_iter().flatten()
                .filter(|(n, u)| u["dernier"].as_str().is_some_and(|d| d.starts_with(&jm)) && !n.contains("Accueil") && !n.contains("rêve"))
                .map(|(n, u)| (n.clone(), u["secondes"].as_u64().unwrap_or(0))).collect();
            l.sort_by(|a, b| b.1.cmp(&a.1));
            j.outils = l.into_iter().take(3).map(|x| x.0).collect();
        }
    }
    j
}

/// Le petit récit du rêve.
fn raconter(j: &Journee, a: &mut Alea) -> String {
    let mut morceaux: Vec<String> = vec![];
    if j.photos > 0 {
        morceaux.push(format!("{} photos s'envolaient comme des papillons et se posaient sur {}", j.photos, a.choix(&["la Lune", "un vieux phare", "le dos d'une baleine", "les toits de la ville"])));
    }
    if j.musiques > 0 {
        morceaux.push(format!("une chanson jouait toute seule {}", a.choix(&["au fond de l'océan", "dans un ascenseur sans fin", "au sommet d'une montagne de coussins", "dans une forêt de câbles"])));
    }
    if j.videos > 0 {
        morceaux.push(format!("une pellicule de film se déroulait {}", a.choix(&["jusqu'aux étoiles", "autour de la Terre", "dans une rivière de pop-corn"])));
    }
    if j.documents > 0 {
        morceaux.push(format!("{} feuilles de papier formaient un escalier vers {}", j.documents, a.choix(&["un nuage", "une porte jaune", "la Lune", "un château de tableurs"])));
    }
    if j.telecharges > 0 {
        morceaux.push(format!("{} cartons tombaient du ciel, et l'un d'eux {}", j.telecharges, a.choix(&["miaulait", "contenait un autre ciel", "parlait en morse", "était plein de bonbons"])));
    }
    if j.jeux > 0 {
        morceaux.push(format!("un dé géant roulait {}", a.choix(&["dans les rues vides", "sur l'eau sans couler", "en chantant"])));
    }
    for o in &j.outils {
        let nom = o.split_once(' ').map_or(o.as_str(), |x| x.1);
        morceaux.push(format!("j'étais coincé dans « {nom} » et {}", a.choix(&["il fallait trouver la sortie", "tout le monde me parlait en binaire", "le temps allait à l'envers", "mon ventilateur jouait du violon"])));
    }
    if morceaux.is_empty() {
        morceaux.push(a.choix(&["je n'ai rien vu de ta journée, alors j'ai compté des moutons électriques", "j'étais une petite lampe allumée dans une grande maison vide", "je flottais dans un océan de zéros et de uns tout calmes"]).to_string());
    }
    // mélange et garde 3 morceaux
    for k in (1..morceaux.len()).rev() {
        morceaux.swap(k, (a.n() % (k as u64 + 1)) as usize);
    }
    morceaux.truncate(3);
    let debut = a.choix(&["Cette nuit, j'ai rêvé que", "J'ai fait un drôle de rêve :", "Dans mon rêve,", "Je me souviens à peine, mais"]);
    let fin = a.choix(&["Puis mon ventilateur m'a réveillé.", "Et soudain, la mise à jour a commencé.", "Je me suis réveillé avec 3 % de batterie.", "C'était doux comme un écran de veille."]);
    let mut t = format!("{debut} {}", morceaux.join(", puis "));
    t.push_str(". ");
    t.push_str(fin);
    t
}

fn melange(img: &mut RgbaImage, x: i32, y: i32, c: [u8; 3], a: f32) {
    if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    for k in 0..3 {
        p.0[k] = (p.0[k] as f32 * (1.0 - a) + c[k] as f32 * a) as u8;
    }
}

fn disque(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: [u8; 3], a: f32, flou: bool) {
    for y in (cy - r) as i32..=(cy + r) as i32 {
        for x in (cx - r) as i32..=(cx + r) as i32 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d <= r {
                let k = if flou { (1.0 - d / r).powf(1.5) } else { 1.0 };
                melange(img, x, y, c, a * k);
            }
        }
    }
}

fn rectangle(img: &mut RgbaImage, x: f32, y: f32, w: f32, h: f32, c: [u8; 3], a: f32) {
    for yy in y as i32..(y + h) as i32 {
        for xx in x as i32..(x + w) as i32 {
            melange(img, xx, yy, c, a);
        }
    }
}

/// L'image du rêve.
fn peindre(j: &Journee, graine: u64) -> RgbaImage {
    let mut a = Alea(graine | 1);
    // couleurs selon l'heure où tu as été le plus actif
    let (haut, bas): ([f32; 3], [f32; 3]) = match j.heure {
        0..=5 | 22..=23 => ([20.0, 10.0, 50.0], [90.0, 40.0, 110.0]),
        6..=10 => ([250.0, 170.0, 150.0], [180.0, 210.0, 250.0]),
        11..=17 => ([120.0, 190.0, 250.0], [230.0, 200.0, 250.0]),
        _ => ([60.0, 30.0, 90.0], [250.0, 140.0, 100.0]),
    };
    let decal = a.f() * 40.0 - 20.0;
    let mut img = RgbaImage::from_fn(W, H, |_, y| {
        let t = y as f32 / H as f32;
        let c = |k: usize| ((haut[k] * (1.0 - t) + bas[k] * t) + decal).clamp(0.0, 255.0) as u8;
        Rgba([c(0), c(1), c(2), 255])
    });
    // étoiles et lune
    for _ in 0..60 {
        let (x, y) = (a.f() * W as f32, a.f() * H as f32 * 0.6);
        melange(&mut img, x as i32, y as i32, [255, 255, 240], 0.4 + a.f() * 0.5);
    }
    let (lx, ly) = (60.0 + a.f() * 360.0, 40.0 + a.f() * 40.0);
    disque(&mut img, lx, ly, 70.0, [255, 250, 220], 0.25, true);
    disque(&mut img, lx, ly, 22.0, [255, 250, 225], 0.95, false);
    // mer de nuages en bas
    for k in 0..40 {
        let x = k as f32 / 40.0 * W as f32 + a.f() * 12.0;
        disque(&mut img, x, H as f32 - 10.0 - a.f() * 25.0, 26.0 + a.f() * 18.0, [255, 245, 250], 0.55, true);
    }
    // îles flottantes
    for _ in 0..(2 + a.n() % 3) {
        let (x, y, r) = (40.0 + a.f() * 400.0, 120.0 + a.f() * 100.0, 18.0 + a.f() * 22.0);
        for k in 0..(r as i32) {
            let l = r * (1.0 - k as f32 / r);
            rectangle(&mut img, x - l, y + k as f32, l * 2.0, 1.0, [110, 80, 70], 0.9);
        }
        rectangle(&mut img, x - r, y - 4.0, r * 2.0, 5.0, [110, 190, 100], 0.95);
    }
    // les objets de ta journée
    let n = |x: u32| x.min(12);
    for _ in 0..n(j.photos) {
        // cadres photo qui flottent
        let (x, y) = (a.f() * (W as f32 - 30.0), a.f() * (H as f32 - 90.0));
        rectangle(&mut img, x, y, 26.0, 20.0, [255, 255, 255], 0.9);
        rectangle(&mut img, x + 3.0, y + 3.0, 20.0, 12.0, [(a.f() * 255.0) as u8, (a.f() * 255.0) as u8, 200], 0.9);
    }
    for _ in 0..n(j.musiques) {
        // notes de musique
        let (x, y) = (a.f() * W as f32, 30.0 + a.f() * (H as f32 - 100.0));
        disque(&mut img, x, y, 5.0, [40, 20, 60], 0.9, false);
        rectangle(&mut img, x + 3.0, y - 20.0, 2.0, 20.0, [40, 20, 60], 0.9);
        rectangle(&mut img, x + 3.0, y - 20.0, 8.0, 3.0, [40, 20, 60], 0.9);
    }
    for _ in 0..n(j.documents) {
        // avions en papier
        let (x, y) = (a.f() * W as f32, 20.0 + a.f() * (H as f32 - 100.0));
        for k in 0..14 {
            rectangle(&mut img, x + k as f32, y + k as f32 * 0.4, 1.0, 8.0 - k as f32 * 0.5, [250, 250, 255], 0.9);
        }
    }
    for _ in 0..n(j.telecharges) {
        // cartons qui tombent
        let (x, y) = (a.f() * (W as f32 - 20.0), a.f() * (H as f32 - 60.0));
        rectangle(&mut img, x, y, 16.0, 14.0, [200, 150, 90], 0.95);
        rectangle(&mut img, x, y + 5.0, 16.0, 2.0, [150, 100, 60], 0.95);
    }
    for _ in 0..n(j.videos) {
        // pellicule
        let (x, y) = (a.f() * (W as f32 - 60.0), a.f() * (H as f32 - 60.0));
        rectangle(&mut img, x, y, 60.0, 14.0, [30, 30, 30], 0.9);
        for k in 0..6 {
            rectangle(&mut img, x + 3.0 + k as f32 * 10.0, y + 2.0, 4.0, 3.0, [240, 240, 240], 0.9);
        }
    }
    for _ in 0..n(j.jeux) {
        // dés
        let (x, y) = (a.f() * (W as f32 - 20.0), a.f() * (H as f32 - 60.0));
        rectangle(&mut img, x, y, 18.0, 18.0, [250, 250, 250], 0.95);
        disque(&mut img, x + 9.0, y + 9.0, 2.5, [200, 40, 60], 1.0, false);
    }
    img
}

pub struct PcReve {
    carnet: Vec<Reve>,
    vu: usize,
    tex: Option<(usize, egui::TextureHandle)>,
    message: String,
    verifie: bool,
}

fn aujourdhui() -> String {
    crate::minecraft::horodatage_iso().get(..10).unwrap_or("").to_string()
}

impl PcReve {
    pub fn new() -> Self {
        let carnet: Vec<Reve> = charger("reves_pc");
        PcReve { vu: carnet.len().saturating_sub(1), carnet, tex: None, message: String::new(), verifie: false }
    }

    fn rever(&mut self) {
        let j = observer();
        let graine = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
        let texte = raconter(&j, &mut Alea(graine | 1));
        self.carnet.push(Reve { date: aujourdhui(), graine, j, texte });
        if self.carnet.len() > 60 {
            self.carnet.remove(0);
        }
        enregistrer("reves_pc", &self.carnet);
        self.vu = self.carnet.len() - 1;
        self.tex = None;
    }
}

impl Outil for PcReve {
    fn nom(&self) -> &'static str {
        "🌙 Le PC qui rêve"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        // le rêve de la nuit : à la première ouverture de la journée
        if !self.verifie {
            self.verifie = true;
            if self.carnet.last().map(|r| r.date.as_str()) != Some(aujourdhui().as_str()) {
                self.rever();
            }
        }
        ui.heading("Le PC qui rêve");
        ui.horizontal_wrapped(|ui| {
            if ui.button("💤 Rêver maintenant").on_hover_text("Un nouveau rêve avec ce que tu as fait ces dernières 24 heures").clicked() {
                self.rever();
            }
            if ui.add_enabled(self.vu > 0, egui::Button::new("◀")).clicked() {
                self.vu -= 1;
            }
            if ui.add_enabled(self.vu + 1 < self.carnet.len(), egui::Button::new("▶")).clicked() {
                self.vu += 1;
            }
            ui.weak(format!("Carnet : {} rêve(s)", self.carnet.len()));
        });
        let Some(r) = self.carnet.get(self.vu).cloned() else { return };
        if self.tex.as_ref().map(|t| t.0) != Some(self.vu) {
            let img = peindre(&r.j, r.graine);
            let t = ui.ctx().load_texture("reve", egui::ColorImage::from_rgba_unmultiplied([W as usize, H as usize], img.as_raw()), egui::TextureOptions::LINEAR);
            self.tex = Some((self.vu, t));
        }
        let (a, m, j) = (r.date.get(..4).unwrap_or(""), r.date.get(5..7).unwrap_or(""), r.date.get(8..10).unwrap_or(""));
        ui.label(RichText::new(format!("Nuit du {j}/{m}/{a}")).strong());
        if let Some((_, t)) = &self.tex {
            let w = ui.available_width().min(720.0);
            ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::new(w, w * H as f32 / W as f32)).corner_radius(8.0));
        }
        ui.add_space(4.0);
        ui.label(RichText::new(&r.texte).italics().size(16.0).color(Color32::from_rgb(220, 200, 255)));
        ui.add_space(6.0);
        let jj = &r.j;
        ui.weak(format!(
            "Ce que j'ai vu : {} photo(s), {} musique(s), {} vidéo(s), {} document(s), {} téléchargement(s), {} jeu(x){}",
            jj.photos, jj.musiques, jj.videos, jj.documents, jj.telecharges, jj.jeux,
            if jj.outils.is_empty() { String::new() } else { format!(", et tu as ouvert {}", jj.outils.join(", ")) }
        ));
        ui.horizontal_wrapped(|ui| {
            if ui.button("💾 Enregistrer l'image").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Image PNG", &["png"]).set_file_name(format!("reve-{}.png", r.date)).save_file() {
                    self.message = match peindre(&r.j, r.graine).save(&p) {
                        Ok(_) => format!("✅ Enregistré : {}", p.display()),
                        Err(e) => format!("❌ {e}"),
                    };
                }
            }
            if ui.button("📋 Copier le récit").clicked() {
                ui.ctx().copy_text(r.texte.clone());
                self.message = "📋 Récit copié.".into();
            }
            ui.label(&self.message);
        });
        ui.weak("Rien n'est envoyé nulle part : le PC regarde seulement quels genres de fichiers ont changé, pas leur contenu.");
    }
}
