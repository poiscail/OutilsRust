//! Créatif :
//! * 📜 Créateur d'affiches : concert, fête, objet ou animal perdu, vide-grenier, à vendre (avec languettes
//!   à détacher), en image prête à imprimer ;
//! * 🔁 Générateur de motifs sans couture : tissus, papiers peints, fonds d'écran qui se répètent à l'infini.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, RichText};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);

// ---------------------------------------------------------------------------------------------------
// Petit dessin sur image (avec répétition des bords pour les motifs)
// ---------------------------------------------------------------------------------------------------

fn melange(img: &mut RgbaImage, x: i64, y: i64, c: [u8; 4], repete: bool) {
    let (w, h) = (img.width() as i64, img.height() as i64);
    let (x, y) = if repete { (x.rem_euclid(w), y.rem_euclid(h)) } else { (x, y) };
    if x < 0 || y < 0 || x >= w || y >= h {
        return;
    }
    let a = c[3] as u32;
    let p = img.get_pixel_mut(x as u32, y as u32);
    for i in 0..3 {
        p.0[i] = ((p.0[i] as u32 * (255 - a) + c[i] as u32 * a) / 255) as u8;
    }
    p.0[3] = p.0[3].max(c[3]);
}

pub fn disque(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: [u8; 4], repete: bool) {
    for y in (cy - r).floor() as i64..=(cy + r).ceil() as i64 {
        for x in (cx - r).floor() as i64..=(cx + r).ceil() as i64 {
            if (x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2) <= r * r {
                melange(img, x, y, c, repete);
            }
        }
    }
}

pub fn polygone(img: &mut RgbaImage, pts: &[(f32, f32)], c: [u8; 4], repete: bool) {
    if pts.len() < 3 {
        return;
    }
    let (x0, x1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    for y in y0.floor() as i64..=y1.ceil() as i64 {
        let fy = y as f32 + 0.5;
        // intersections de la ligne avec les côtés
        let mut xs: Vec<f32> = vec![];
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if (a.1 <= fy && b.1 > fy) || (b.1 <= fy && a.1 > fy) {
                xs.push(a.0 + (fy - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for paire in xs.chunks(2) {
            if paire.len() == 2 {
                for x in (paire[0] - 0.5).ceil().max(x0.floor()) as i64..=(paire[1] - 0.5).floor().min(x1.ceil()) as i64 {
                    melange(img, x, y, c, repete);
                }
            }
        }
    }
}

pub fn rectangle(img: &mut RgbaImage, x: f32, y: f32, w: f32, h: f32, c: [u8; 4], repete: bool) {
    polygone(img, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c, repete);
}

/// Texture egui depuis une image (aperçu).
fn texture(ctx: &egui::Context, nom: &str, img: &RgbaImage) -> egui::TextureHandle {
    ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
}

fn enregistrer_png(img: &RgbaImage, nom: &str) -> String {
    match rfd::FileDialog::new().add_filter("Image PNG", &["png"]).set_file_name(nom).save_file() {
        Some(p) => match img.save(&p) {
            Ok(_) => format!("✅ Enregistré : {}", p.display()),
            Err(e) => format!("❌ {e}"),
        },
        None => String::new(),
    }
}

// ===================================================================================================
// 📜 Affiches
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug, Default)]
pub enum Modele {
    #[default]
    Concert,
    Fete,
    Perdu,
    VideGrenier,
    AVendre,
    Libre,
}

impl Modele {
    pub const TOUS: [Modele; 6] = [Modele::Concert, Modele::Fete, Modele::Perdu, Modele::VideGrenier, Modele::AVendre, Modele::Libre];
    pub fn nom(self) -> &'static str {
        match self {
            Modele::Concert => "🎸 Concert",
            Modele::Fete => "🎉 Fête",
            Modele::Perdu => "🔍 Perdu",
            Modele::VideGrenier => "🧺 Vide-grenier",
            Modele::AVendre => "🏷 À vendre",
            Modele::Libre => "✏ Libre",
        }
    }
    /// textes d'exemple : titre, sous-titre, date, lieu, texte, contact
    fn exemple(self) -> [&'static str; 6] {
        match self {
            Modele::Concert => ["LES CHATS SAUVAGES", "en concert", "Samedi 14 mars · 20 h 30", "Salle des fêtes", "Rock, pop et bonne humeur. Buvette sur place.", "Entrée 5 € · gratuit pour les enfants"],
            Modele::Fete => ["LÉA A 10 ANS !", "Viens faire la fête", "Mercredi 8 avril · 14 h", "12 rue des Lilas", "Goûter, jeux et déguisements. Réponds-moi avant le 1er avril !", "06 00 00 00 00"],
            Modele::Perdu => ["CHAT PERDU", "Il s'appelle Moustache", "Depuis le 3 mai", "Quartier de la gare", "Chat tigré gris, collier rouge, très gentil. Il est peut-être enfermé dans un garage.", "06 00 00 00 00"],
            Modele::VideGrenier => ["VIDE-GRENIER", "de l'école", "Dimanche 21 juin · 8 h – 17 h", "Cour de l'école Jules-Verne", "Jouets, livres, vêtements, vaisselle… Crêpes et café !", "Inscriptions : mairie"],
            Modele::AVendre => ["À VENDRE", "Vélo enfant 20 pouces", "Très bon état", "", "Freins neufs, garde-boue, béquille. Idéal 6-9 ans.", "06 00 00 00 00"],
            Modele::Libre => ["TON TITRE", "sous-titre", "date", "lieu", "Ton texte ici.", "contact"],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug, Default)]
pub enum Decor {
    #[default]
    Rayons,
    Confettis,
    Rayures,
    Uni,
    Cadre,
}

pub const PALETTES: &[(&str, [u8; 3], [u8; 3], [u8; 3])] = &[
    ("Nuit", [25, 20, 50], [255, 95, 162], [250, 210, 90]),
    ("Soleil", [255, 200, 60], [200, 40, 40], [40, 30, 30]),
    ("Océan", [20, 90, 150], [255, 255, 255], [120, 230, 220]),
    ("Forêt", [30, 80, 50], [240, 230, 200], [250, 180, 60]),
    ("Bonbon", [255, 220, 235], [220, 40, 120], [80, 60, 200]),
    ("Alerte", [255, 255, 255], [210, 20, 20], [20, 20, 20]),
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Affiche {
    pub modele: Modele,
    pub textes: [String; 6],
    pub decor: Decor,
    pub palette: usize,
    pub photo: Option<String>,
    pub languettes: bool,
}

impl Default for Affiche {
    fn default() -> Self {
        let m = Modele::Concert;
        Affiche { modele: m, textes: m.exemple().map(String::from), decor: Decor::Rayons, palette: 0, photo: None, languettes: false }
    }
}

/// Coupe un texte en lignes qui tiennent dans `max` pixels.
fn lignes(f: &ab_glyph::FontVec, taille: f32, t: &str, max: f32) -> Vec<String> {
    let mut v = vec![];
    let mut l = String::new();
    for m in t.split_whitespace() {
        let essai = if l.is_empty() { m.to_string() } else { format!("{l} {m}") };
        if crate::creatif::largeur(f, taille, &essai) > max && !l.is_empty() {
            v.push(std::mem::take(&mut l));
            l = m.to_string();
        } else {
            l = essai;
        }
    }
    if !l.is_empty() {
        v.push(l);
    }
    v
}

/// Écrit un texte centré (sur plusieurs lignes si besoin), en réduisant la taille pour tenir. Renvoie le bas.
fn centre(img: &mut RgbaImage, f: &ab_glyph::FontVec, mut taille: f32, y: f32, t: &str, couleur: [u8; 3], max_lignes: usize) -> f32 {
    let lg = img.width() as f32 * 0.86;
    let mut l = lignes(f, taille, t, lg);
    while (l.len() > max_lignes || l.iter().any(|x| crate::creatif::largeur(f, taille, x) > lg)) && taille > 14.0 {
        taille *= 0.92;
        l = lignes(f, taille, t, lg);
    }
    let mut y = y;
    for x in l {
        let w = crate::creatif::largeur(f, taille, &x);
        crate::creatif::ecrire(img, f, taille, (img.width() as f32 - w) / 2.0, y, &x, couleur, None);
        y += taille * 1.2;
    }
    y
}

/// Fabrique l'affiche (A4, 1240 × 1754 pixels = 150 points par pouce).
pub fn dessiner_affiche(a: &Affiche, photo: Option<&RgbaImage>) -> RgbaImage {
    let (w, h) = (1240u32, 1754u32);
    let (_, fond, accent, texte2) = PALETTES[a.palette % PALETTES.len()];
    let mut img = RgbaImage::from_pixel(w, h, Rgba([fond[0], fond[1], fond[2], 255]));
    let acc = [accent[0], accent[1], accent[2], 60];
    let mut graine = 12345u64;
    let mut r = move || {
        graine ^= graine << 13;
        graine ^= graine >> 7;
        graine ^= graine << 17;
        (graine % 10_000) as f32 / 10_000.0
    };
    match a.decor {
        Decor::Rayons => {
            let (cx, cy) = (w as f32 / 2.0, h as f32 * 0.3);
            for k in 0..18 {
                let a0 = k as f32 / 18.0 * std::f32::consts::TAU;
                let a1 = a0 + std::f32::consts::TAU / 36.0;
                polygone(&mut img, &[(cx, cy), (cx + a0.cos() * 3000.0, cy + a0.sin() * 3000.0), (cx + a1.cos() * 3000.0, cy + a1.sin() * 3000.0)], acc, false);
            }
        }
        Decor::Confettis => {
            for _ in 0..260 {
                let c = [[accent[0], accent[1], accent[2], 200], [texte2[0], texte2[1], texte2[2], 200]][(r() * 2.0) as usize % 2];
                let (x, y, s) = (r() * w as f32, r() * h as f32, 6.0 + r() * 16.0);
                if r() < 0.5 {
                    disque(&mut img, x, y, s / 2.0, c, false);
                } else {
                    let an = r() * 3.0;
                    let (dx, dy) = (an.cos() * s, an.sin() * s);
                    polygone(&mut img, &[(x, y), (x + dx, y + dy), (x + dx - dy * 0.4, y + dy + dx * 0.4), (x - dy * 0.4, y + dx * 0.4)], c, false);
                }
            }
        }
        Decor::Rayures => {
            for k in 0..30 {
                let x = k as f32 * 110.0 - 800.0;
                polygone(&mut img, &[(x, 0.0), (x + 50.0, 0.0), (x + 50.0 + 1000.0, h as f32), (x + 1000.0, h as f32)], acc, false);
            }
        }
        Decor::Cadre => {
            for (k, m) in [(0, 30.0), (1, 52.0)] {
                let ep = if k == 0 { 14.0 } else { 4.0 };
                let c = [accent[0], accent[1], accent[2], 255];
                rectangle(&mut img, m, m, w as f32 - 2.0 * m, ep, c, false);
                rectangle(&mut img, m, h as f32 - m - ep, w as f32 - 2.0 * m, ep, c, false);
                rectangle(&mut img, m, m, ep, h as f32 - 2.0 * m, c, false);
                rectangle(&mut img, w as f32 - m - ep, m, ep, h as f32 - 2.0 * m, c, false);
            }
        }
        Decor::Uni => {}
    }
    let Some(f) = crate::creatif::police(&["impact.ttf", "arialbd.ttf", "segoeuib.ttf"]) else { return img };
    let fr = crate::creatif::police(&["segoeui.ttf", "arial.ttf"]).unwrap_or_else(|| crate::creatif::police(&["arialbd.ttf"]).unwrap());
    let t = &a.textes;
    let mut y = 110.0;
    // bandeau d'urgence pour les avis de recherche
    if a.modele == Modele::Perdu {
        rectangle(&mut img, 0.0, 70.0, w as f32, 200.0, [accent[0], accent[1], accent[2], 255], false);
        y = centre(&mut img, &f, 150.0, 92.0, &t[0], fond, 1) + 30.0;
    } else {
        y = centre(&mut img, &f, 170.0, y, &t[0], accent, 2) + 10.0;
    }
    y = centre(&mut img, &fr, 70.0, y, &t[1], texte2, 2) + 30.0;
    // photo
    let bas_reserve = if a.languettes { 330.0 } else { 120.0 };
    if let Some(p) = photo {
        let max_h = (h as f32 - y - bas_reserve - 520.0).max(300.0);
        let max_w = w as f32 * 0.8;
        let e = (max_w / p.width() as f32).min(max_h / p.height() as f32);
        let (pw, ph) = ((p.width() as f32 * e) as u32, (p.height() as f32 * e) as u32);
        let petite = image::imageops::resize(p, pw.max(1), ph.max(1), image::imageops::FilterType::Triangle);
        let x = (w - pw) / 2;
        rectangle(&mut img, x as f32 - 12.0, y - 12.0, pw as f32 + 24.0, ph as f32 + 24.0, [255, 255, 255, 255], false);
        image::imageops::overlay(&mut img, &petite, x as i64, y as i64);
        y += ph as f32 + 50.0;
    } else {
        y += 30.0;
    }
    if !t[2].trim().is_empty() {
        y = centre(&mut img, &f, 80.0, y, &t[2], accent, 2) + 6.0;
    }
    if !t[3].trim().is_empty() {
        y = centre(&mut img, &fr, 60.0, y, &t[3], texte2, 2) + 30.0;
    }
    let couleur_texte = if (fond[0] as u32 + fond[1] as u32 + fond[2] as u32) > 380 { [30, 30, 30] } else { [245, 245, 245] };
    centre(&mut img, &fr, 46.0, y, &t[4], couleur_texte, 6);
    // contact ou languettes à détacher
    if a.languettes && !t[5].trim().is_empty() {
        let n = 8;
        let lw = w as f32 / n as f32;
        let top = h as f32 - 300.0;
        for k in 0..n {
            let x = k as f32 * lw;
            // pointillés de découpe
            for yy in (top as u32..h).step_by(18) {
                rectangle(&mut img, x, yy as f32, 3.0, 9.0, [120, 120, 120, 255], false);
            }
            rectangle(&mut img, x + 3.0, top, lw - 3.0, 300.0, [255, 255, 255, 235], false);
            // texte écrit verticalement
            let taille = 38.0;
            let tl = crate::creatif::largeur(&fr, taille, &t[5]).min(290.0);
            let mut bande = RgbaImage::from_pixel(tl.ceil() as u32 + 6, (taille * 1.3) as u32, Rgba([255, 255, 255, 0]));
            crate::creatif::ecrire(&mut bande, &fr, taille, 3.0, 2.0, &t[5], [20, 20, 20], None);
            let tourne = image::imageops::rotate270(&bande);
            image::imageops::overlay(&mut img, &tourne, (x + (lw - tourne.width() as f32) / 2.0) as i64, (top + 5.0) as i64);
        }
        for xx in (0..w).step_by(18) {
            rectangle(&mut img, xx as f32, top, 9.0, 3.0, [120, 120, 120, 255], false);
        }
    } else if !t[5].trim().is_empty() {
        rectangle(&mut img, 0.0, h as f32 - 130.0, w as f32, 130.0, [accent[0], accent[1], accent[2], 255], false);
        centre(&mut img, &f, 58.0, h as f32 - 105.0, &t[5], fond, 1);
    }
    img
}

pub struct Affiches {
    a: Affiche,
    photo: Option<RgbaImage>,
    tex: Option<egui::TextureHandle>,
    sale: bool,
    image: Option<RgbaImage>,
    message: String,
}

impl Affiches {
    pub fn new() -> Self {
        let a: Affiche = charger("affiche");
        let photo = a.photo.as_ref().and_then(|p| image::open(p).ok()).map(|i| i.to_rgba8());
        Affiches { a, photo, tex: None, sale: true, image: None, message: String::new() }
    }
}

impl Outil for Affiches {
    fn nom(&self) -> &'static str {
        "📜 Créateur d'affiches"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for m in Modele::TOUS {
                if ui.selectable_label(self.a.modele == m, RichText::new(m.nom()).size(16.0)).clicked() && self.a.modele != m {
                    self.a.modele = m;
                    self.a.textes = m.exemple().map(String::from);
                    self.a.languettes = m == Modele::AVendre || m == Modele::Perdu;
                    self.a.decor = match m {
                        Modele::Fete => Decor::Confettis,
                        Modele::Perdu | Modele::AVendre => Decor::Uni,
                        Modele::VideGrenier => Decor::Rayures,
                        _ => Decor::Rayons,
                    };
                    self.a.palette = match m {
                        Modele::Fete => 4,
                        Modele::Perdu => 5,
                        Modele::VideGrenier => 1,
                        Modele::AVendre => 5,
                        _ => 0,
                    };
                    self.sale = true;
                }
            }
        });
        // téléphone : l'aperçu passe sous les champs, en pleine largeur
        let etroit = ui.available_width() < 600.0;
        let largeur_apercu = if etroit { ui.available_width() } else { (ui.available_width() * 0.42).clamp(220.0, 520.0) };
        ui.with_layout(if etroit { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) }, |ui| {
            ui.vertical(|ui| {
                ui.set_width(if etroit { ui.available_width() } else { (ui.available_width() - largeur_apercu - 16.0).max(260.0) });
                let noms = ["Titre", "Sous-titre", "Date", "Lieu", "Texte", "Contact (téléphone…)"];
                egui::Grid::new("affiche_champs").num_columns(2).show(ui, |ui| {
                    for (k, n) in noms.iter().enumerate() {
                        ui.label(*n);
                        let r = if k == 4 { ui.add(egui::TextEdit::multiline(&mut self.a.textes[k]).desired_rows(3).desired_width(f32::INFINITY)) } else { ui.add(egui::TextEdit::singleline(&mut self.a.textes[k]).desired_width(f32::INFINITY)) };
                        if r.changed() {
                            self.sale = true;
                        }
                        ui.end_row();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Décor :");
                    for (d, n) in [(Decor::Rayons, "☀ Rayons"), (Decor::Confettis, "🎊 Confettis"), (Decor::Rayures, "▤ Rayures"), (Decor::Cadre, "▢ Cadre"), (Decor::Uni, "Uni")] {
                        if ui.selectable_label(self.a.decor == d, n).clicked() {
                            self.a.decor = d;
                            self.sale = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Couleurs :");
                    for (k, (n, f, a, _)) in PALETTES.iter().enumerate() {
                        let txt = RichText::new(format!(" {n} ")).background_color(Color32::from_rgb(f[0], f[1], f[2])).color(Color32::from_rgb(a[0], a[1], a[2]));
                        if ui.selectable_label(self.a.palette == k, txt).clicked() {
                            self.a.palette = k;
                            self.sale = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("🖼 Ajouter une photo").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]).pick_file() {
                            self.photo = image::open(&p).ok().map(|i| i.to_rgba8());
                            self.a.photo = self.photo.as_ref().map(|_| p.display().to_string());
                            self.sale = true;
                        }
                    }
                    if self.photo.is_some() && ui.button("✖ Enlever la photo").clicked() {
                        self.photo = None;
                        self.a.photo = None;
                        self.sale = true;
                    }
                    if ui.checkbox(&mut self.a.languettes, "✂ Languettes à détacher avec le contact").changed() {
                        self.sale = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(RichText::new("💾 Enregistrer en image (A4)").size(16.0)).clicked() {
                        if let Some(i) = &self.image {
                            self.message = enregistrer_png(i, "affiche.png");
                        }
                    }
                });
                if !self.message.is_empty() {
                    ui.label(&self.message);
                }
            });
            if self.sale {
                self.sale = false;
                let img = dessiner_affiche(&self.a, self.photo.as_ref());
                let petite = image::imageops::resize(&img, 620, 877, image::imageops::FilterType::Triangle);
                self.tex = Some(texture(ui.ctx(), "affiche", &petite));
                self.image = Some(img);
                enregistrer("affiche", &self.a);
            }
            if let Some(t) = &self.tex {
                ui.add(egui::Image::new(t).fit_to_exact_size(egui::vec2(largeur_apercu, largeur_apercu * 1754.0 / 1240.0)));
            }
        });
    }
}

// ===================================================================================================
// 🔁 Motifs sans couture
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug, Default)]
pub enum Genre {
    #[default]
    Pois,
    Carreaux,
    Chevrons,
    Ecailles,
    Terrazzo,
    Etoiles,
    Vagues,
    Image,
}

impl Genre {
    pub const TOUS: [Genre; 8] = [Genre::Pois, Genre::Carreaux, Genre::Chevrons, Genre::Ecailles, Genre::Terrazzo, Genre::Etoiles, Genre::Vagues, Genre::Image];
    fn nom(self) -> &'static str {
        match self {
            Genre::Pois => "⚫ Pois",
            Genre::Carreaux => "▦ Vichy",
            Genre::Chevrons => "〰 Chevrons",
            Genre::Ecailles => "🐟 Écailles",
            Genre::Terrazzo => "🔶 Terrazzo",
            Genre::Etoiles => "⭐ Étoiles",
            Genre::Vagues => "🌊 Vagues",
            Genre::Image => "🖼 Depuis une photo",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Motif {
    pub genre: Genre,
    pub couleurs: [[u8; 3]; 4],
    pub taille: u32,
    pub densite: f32,
    pub graine: u64,
}

impl Default for Motif {
    fn default() -> Self {
        Motif { genre: Genre::Pois, couleurs: [[250, 240, 225], [230, 90, 110], [60, 120, 160], [240, 190, 70]], taille: 256, densite: 0.5, graine: 7 }
    }
}

/// Fabrique la tuile (qui se raccorde parfaitement sur ses 4 bords). Dessinée en double taille puis réduite
/// pour adoucir les contours.
pub fn tuile(m: &Motif, photo: Option<&RgbaImage>) -> RgbaImage {
    if m.genre == Genre::Image {
        if let Some(p) = photo {
            // miroir : l'image, retournée horizontalement et verticalement, se raccorde toujours
            let s = m.taille / 2;
            let base = image::imageops::resize(p, s, s, image::imageops::FilterType::Triangle);
            let mut t = RgbaImage::new(s * 2, s * 2);
            image::imageops::overlay(&mut t, &base, 0, 0);
            image::imageops::overlay(&mut t, &image::imageops::flip_horizontal(&base), s as i64, 0);
            image::imageops::overlay(&mut t, &image::imageops::flip_vertical(&base), 0, s as i64);
            image::imageops::overlay(&mut t, &image::imageops::rotate180(&base), s as i64, s as i64);
            return t;
        }
    }
    let n = m.taille * 2;
    let nf = n as f32;
    let c = |k: usize| [m.couleurs[k][0], m.couleurs[k][1], m.couleurs[k][2], 255];
    let mut img = RgbaImage::from_pixel(n, n, Rgba(c(0)));
    let mut s = m.graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut r = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s % 100_000) as f32 / 100_000.0
    };
    let d = m.densite.clamp(0.05, 1.0);
    match m.genre {
        Genre::Pois => {
            // grille décalée : 2 pois par cellule, nombre de cellules entier pour raccorder
            let k = (2.0 + d * 6.0).round();
            let pasx = nf / k;
            for i in 0..k as i32 {
                for j in 0..k as i32 {
                    let (x, y) = (i as f32 * pasx + pasx / 2.0, j as f32 * pasx + pasx / 2.0);
                    disque(&mut img, x, y, pasx * 0.22, c(1), true);
                    disque(&mut img, x + pasx / 2.0, y + pasx / 2.0, pasx * 0.12, c(2), true);
                }
            }
        }
        Genre::Carreaux => {
            let k = (2.0 + d * 8.0).round();
            let pasx = nf / k;
            let mut b = c(1);
            b[3] = 110;
            for i in 0..k as i32 {
                rectangle(&mut img, i as f32 * pasx, 0.0, pasx / 2.0, nf, b, true);
                rectangle(&mut img, 0.0, i as f32 * pasx, nf, pasx / 2.0, b, true);
                let mut l = c(3);
                l[3] = 160;
                rectangle(&mut img, i as f32 * pasx + pasx * 0.72, 0.0, nf / 160.0, nf, l, true);
            }
        }
        Genre::Chevrons => {
            let k = (2.0 + d * 6.0).round();
            let pasy = nf / k;
            let ep = pasy * 0.35;
            for j in 0..k as i32 {
                for i in 0..k as i32 {
                    let (x, y) = (i as f32 * nf / k, j as f32 * pasy);
                    let w = nf / k;
                    let col = if j % 2 == 0 { c(1) } else { c(2) };
                    polygone(&mut img, &[(x, y + pasy * 0.5), (x + w / 2.0, y), (x + w / 2.0, y + ep), (x, y + pasy * 0.5 + ep)], col, true);
                    polygone(&mut img, &[(x + w / 2.0, y), (x + w, y + pasy * 0.5), (x + w, y + pasy * 0.5 + ep), (x + w / 2.0, y + ep)], col, true);
                }
            }
        }
        Genre::Ecailles => {
            let k = (3.0 + d * 6.0).round();
            let pas = nf / k;
            for j in (0..(k as i32) * 2).rev() {
                for i in 0..k as i32 {
                    let x = i as f32 * pas + if j % 2 == 1 { pas / 2.0 } else { 0.0 };
                    let y = j as f32 * pas / 2.0;
                    disque(&mut img, x, y, pas * 0.56, c(2), true);
                    disque(&mut img, x, y, pas * 0.48, c(1 + (j as usize % 3).min(2)), true);
                    disque(&mut img, x, y + pas * 0.12, pas * 0.3, [255, 255, 255, 40], true);
                }
            }
        }
        Genre::Terrazzo => {
            let nb = (30.0 + d * 220.0) as usize;
            for _ in 0..nb {
                let (x, y, t) = (r() * nf, r() * nf, nf * (0.01 + r() * 0.045));
                let col = c(1 + (r() * 3.0) as usize % 3);
                let cotes = 3 + (r() * 4.0) as usize;
                let a0 = r() * 6.3;
                let pts: Vec<(f32, f32)> = (0..cotes).map(|k| {
                    let a = a0 + k as f32 / cotes as f32 * 6.283;
                    let rr = t * (0.6 + r() * 0.5);
                    (x + a.cos() * rr, y + a.sin() * rr)
                }).collect();
                polygone(&mut img, &pts, col, true);
            }
        }
        Genre::Etoiles => {
            let nb = (8.0 + d * 60.0) as usize;
            for _ in 0..nb {
                let (x, y, t) = (r() * nf, r() * nf, nf * (0.015 + r() * 0.05));
                let col = c(1 + (r() * 3.0) as usize % 3);
                let a0 = r() * 6.3;
                let pts: Vec<(f32, f32)> = (0..10).map(|k| {
                    let a = a0 + k as f32 * 0.6283;
                    let rr = if k % 2 == 0 { t } else { t * 0.45 };
                    (x + a.cos() * rr, y + a.sin() * rr)
                }).collect();
                polygone(&mut img, &pts, col, true);
            }
        }
        Genre::Vagues => {
            let k = (3.0 + d * 8.0).round() as i32;
            let pas = nf / k as f32;
            for j in 0..k {
                let col = c(1 + (j as usize % 3));
                let y0 = j as f32 * pas;
                // une période entière de sinus sur la largeur : raccord parfait
                let mut pts: Vec<(f32, f32)> = (0..=64).map(|i| {
                    let x = i as f32 / 64.0 * nf;
                    (x, y0 + (x / nf * std::f32::consts::TAU * 2.0).sin() * pas * 0.25)
                }).collect();
                let bas: Vec<(f32, f32)> = pts.iter().rev().map(|(x, y)| (*x, y + pas * 0.45)).collect();
                pts.extend(bas);
                polygone(&mut img, &pts, col, true);
            }
        }
        Genre::Image => {}
    }
    image::imageops::resize(&img, m.taille, m.taille, image::imageops::FilterType::Triangle)
}

/// Répète la tuile sur une grande image (fond d'écran).
pub fn repeter(t: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::new(w, h);
    for y in (0..h).step_by(t.height() as usize) {
        for x in (0..w).step_by(t.width() as usize) {
            image::imageops::overlay(&mut img, t, x as i64, y as i64);
        }
    }
    img
}

#[cfg(not(target_os = "android"))]
fn mettre_en_fond(p: &std::path::Path) -> String {
    #[cfg(windows)]
    {
        crate::systeme::fond_bureau(p);
        return "✅ Fond d'écran changé".into();
    }
    #[cfg(all(unix, not(target_os = "android")))]
    {
        let uri = format!("file://{}", p.display());
        let ok = ["picture-uri", "picture-uri-dark"].iter().all(|k| std::process::Command::new("gsettings").args(["set", "org.gnome.desktop.background", k, &uri]).status().is_ok_and(|s| s.success()));
        return if ok { "✅ Fond d'écran changé".into() } else { format!("Image enregistrée : {} (choisis-la comme fond d'écran dans les réglages)", p.display()) };
    }
    #[allow(unreachable_code)]
    String::new()
}

pub struct Motifs {
    m: Motif,
    photo: Option<RgbaImage>,
    tuile: Option<RgbaImage>,
    tex: Option<egui::TextureHandle>,
    sale: bool,
    message: String,
}

impl Motifs {
    pub fn new() -> Self {
        Motifs { m: charger("motif"), photo: None, tuile: None, tex: None, sale: true, message: String::new() }
    }
}

impl Outil for Motifs {
    fn nom(&self) -> &'static str {
        "🔁 Motifs sans couture"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for g in Genre::TOUS {
                if ui.selectable_label(self.m.genre == g, RichText::new(g.nom()).size(15.0)).clicked() {
                    self.m.genre = g;
                    self.sale = true;
                    if g == Genre::Image && self.photo.is_none() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]).pick_file() {
                            self.photo = image::open(p).ok().map(|i| i.to_rgba8());
                        }
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["Fond", "Couleur 1", "Couleur 2", "Couleur 3"].iter().enumerate() {
                ui.label(*n);
                if ui.color_edit_button_srgb(&mut self.m.couleurs[k]).changed() {
                    self.sale = true;
                }
            }
            if ui.button("🎨 Couleurs au hasard").clicked() {
                let teinte = hasard(360) as f32;
                for k in 0..4 {
                    let c = egui::ecolor::Hsva::new(((teinte + k as f32 * 70.0) % 360.0) / 360.0, if k == 0 { 0.12 } else { 0.6 }, if k == 0 { 0.97 } else { 0.85 }, 1.0);
                    let c: Color32 = c.into();
                    self.m.couleurs[k] = [c.r(), c.g(), c.b()];
                }
                self.sale = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.add(egui::Slider::new(&mut self.m.densite, 0.05..=1.0).text("densité")).changed() {
                self.sale = true;
            }
            if ui.available_size_before_wrap().x < 300.0 {
                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
            }
            if ui.add(egui::Slider::new(&mut self.m.taille, 128..=512).step_by(64.0).text("taille de la tuile")).changed() {
                self.sale = true;
            }
            if ui.button("🎲 Autre tirage").clicked() {
                self.m.graine = hasard(1_000_000);
                self.sale = true;
            }
        });
        if self.sale {
            self.sale = false;
            let t = tuile(&self.m, self.photo.as_ref());
            self.tex = Some(texture(ui.ctx(), "motif", &t));
            self.tuile = Some(t);
            enregistrer("motif", &self.m);
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(t) = &self.tuile {
                if ui.button("💾 Tuile (PNG)").on_hover_text("La petite image qui se répète : pour un logiciel de couture ou de dessin").clicked() {
                    self.message = enregistrer_png(t, "motif.png");
                }
                if ui.button("💾 Grande image 1920 × 1080").clicked() {
                    self.message = enregistrer_png(&repeter(t, 1920, 1080), "fond_motif.png");
                }
                #[cfg(not(target_os = "android"))]
                if ui.button("🖥 Mettre en fond d'écran").clicked() {
                    let p = crate::outil::racine().join("fond_motif.png");
                    let _ = std::fs::create_dir_all(crate::outil::racine());
                    self.message = match repeter(t, 2560, 1440).save(&p) {
                        Ok(_) => mettre_en_fond(&p),
                        Err(e) => format!("❌ {e}"),
                    };
                }
            }
        });
        if !self.message.is_empty() {
            ui.label(RichText::new(&self.message).color(ROSE));
        }
        // aperçu : la tuile répétée pour vérifier les raccords
        if let Some(t) = &self.tex {
            let cote = (self.m.taille as f32 * 0.6).max(70.0);
            let zone = ui.available_size();
            let (r, p) = ui.allocate_painter(zone, egui::Sense::hover());
            let mut y = r.rect.top();
            while y < r.rect.bottom() {
                let mut x = r.rect.left();
                while x < r.rect.right() {
                    p.image(t.id(), egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(cote, cote)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    x += cote;
                }
                y += cote;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuiles_raccord() {
        for g in Genre::TOUS {
            if g == Genre::Image {
                continue;
            }
            let m = Motif { genre: g, taille: 128, ..Default::default() };
            let t = tuile(&m, None);
            assert_eq!(t.dimensions(), (128, 128));
            // bords opposés proches (raccord) : différence moyenne faible
            let mut ecart = 0u64;
            for k in 0..128 {
                let (a, b) = (t.get_pixel(0, k), t.get_pixel(127, k));
                ecart += (0..3).map(|i| (a.0[i] as i64 - b.0[i] as i64).unsigned_abs()).sum::<u64>();
            }
            assert!(ecart / 128 < 140, "{g:?} : {}", ecart / 128);
        }
        let photo = RgbaImage::from_pixel(50, 30, Rgba([10, 20, 30, 255]));
        let m = Motif { genre: Genre::Image, ..Default::default() };
        assert_eq!(tuile(&m, Some(&photo)).width(), 256);
        assert_eq!(repeter(&tuile(&Motif::default(), None), 600, 300).dimensions(), (600, 300));
    }

    #[test]
    fn affiche() {
        for m in Modele::TOUS {
            let a = Affiche { modele: m, textes: m.exemple().map(String::from), languettes: true, ..Default::default() };
            let img = dessiner_affiche(&a, Some(&RgbaImage::from_pixel(400, 300, Rgba([200, 0, 0, 255]))));
            assert_eq!(img.dimensions(), (1240, 1754));
        }
    }
}
