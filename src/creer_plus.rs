//! Créer, suite : cartes de créatures à collectionner (380), planche de stickers à imprimer (382),
//! dessin au sable qui tombe (385). Aucun code propre à Windows : PC, Linux et téléphone.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Sense, Vec2};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::path::Path;

fn texture(ctx: &egui::Context, nom: &str, img: &RgbaImage) -> egui::TextureHandle {
    ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
}

/// Enregistre une image : boîte « Enregistrer sous » sur PC et Linux, dossier Images/Outils sur téléphone.
fn sauver(img: &RgbaImage, nom: &str) -> String {
    #[cfg(target_os = "android")]
    let p = {
        let d = crate::outil::racine().join("Pictures/Outils");
        let _ = std::fs::create_dir_all(&d);
        Some(d.join(nom))
    };
    #[cfg(not(target_os = "android"))]
    let p = rfd::FileDialog::new().add_filter("Image PNG", &["png"]).set_file_name(nom).save_file();
    match p {
        Some(p) => match img.save(&p) {
            Ok(_) => format!("✅ Enregistré : {}", p.display()),
            Err(e) => format!("❌ {e}"),
        },
        None => String::new(),
    }
}

/// Ellipse pleine (bord adouci).
fn ellipse(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 4]) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    for y in ((cy - ry - 1.0) as i32).max(0)..((cy + ry + 2.0) as i32).min(h) {
        for x in ((cx - rx - 1.0) as i32).max(0)..((cx + rx + 2.0) as i32).min(w) {
            let d = (((x as f32 + 0.5 - cx) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2)).sqrt();
            let a = ((1.0 - d) * rx.min(ry)).clamp(0.0, 1.0) * c[3] as f32 / 255.0;
            if a > 0.0 {
                melanger(img.get_pixel_mut(x as u32, y as u32), c, a);
            }
        }
    }
}

fn melanger(p: &mut Rgba<u8>, c: [u8; 4], a: f32) {
    for k in 0..3 {
        p[k] = (p[k] as f32 * (1.0 - a) + c[k] as f32 * a) as u8;
    }
    p[3] = p[3].max((a * 255.0) as u8);
}

/// Rectangle aux coins arrondis.
fn rect_arrondi(img: &mut RgbaImage, x: f32, y: f32, l: f32, h: f32, r: f32, c: [u8; 4]) {
    let (w, hh) = (img.width() as i32, img.height() as i32);
    for py in (y as i32).max(0)..((y + h) as i32).min(hh) {
        for px in (x as i32).max(0)..((x + l) as i32).min(w) {
            let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
            let dx = (x + r - fx).max(fx - (x + l - r)).max(0.0);
            let dy = (y + r - fy).max(fy - (y + h - r)).max(0.0);
            let a = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) * c[3] as f32 / 255.0;
            if a > 0.0 {
                melanger(img.get_pixel_mut(px as u32, py as u32), c, a);
            }
        }
    }
}

/// Coupe un texte en lignes qui tiennent dans `max` pixels.
fn couper(f: &ab_glyph::FontVec, taille: f32, t: &str, max: f32) -> Vec<String> {
    let mut lignes = vec![];
    for para in t.lines() {
        let mut l = String::new();
        for m in para.split_whitespace() {
            let essai = if l.is_empty() { m.to_string() } else { format!("{l} {m}") };
            if crate::creatif::largeur(f, taille, &essai) > max && !l.is_empty() {
                lignes.push(std::mem::replace(&mut l, m.to_string()));
            } else {
                l = essai;
            }
        }
        lignes.push(l);
    }
    lignes
}

/// Image recadrée pour remplir exactement l × h.
fn couvrir(img: &RgbaImage, l: u32, h: u32) -> RgbaImage {
    let e = (l as f32 / img.width() as f32).max(h as f32 / img.height() as f32);
    let (nl, nh) = (((img.width() as f32 * e).ceil() as u32).max(l), ((img.height() as f32 * e).ceil() as u32).max(h));
    let r = image::imageops::resize(img, nl, nh, image::imageops::FilterType::Triangle);
    image::imageops::crop_imm(&r, (nl - l) / 2, (nh - h) / 2, l, h).to_image()
}

fn charger_image(p: &str) -> Option<RgbaImage> {
    image::open(p).ok().map(|i| i.to_rgba8())
}

// ===================================================================================================
// 🃏 Cartes de créatures (380)
// ===================================================================================================

/// Éléments : nom, couleur du cadre, couleur claire du fond.
const ELEMENTS: [(&str, [u8; 3], [u8; 3]); 8] = [
    ("Feu", [214, 72, 40], [255, 214, 180]),
    ("Eau", [40, 110, 210], [190, 220, 255]),
    ("Plante", [60, 160, 70], [205, 240, 195]),
    ("Foudre", [230, 180, 20], [255, 244, 180]),
    ("Ombre", [90, 60, 130], [215, 200, 240]),
    ("Lumière", [220, 200, 120], [255, 250, 225]),
    ("Roche", [140, 100, 70], [230, 210, 190]),
    ("Vent", [110, 190, 200], [215, 245, 248]),
];

#[derive(Serialize, Deserialize, Clone, PartialEq, Hash)]
#[serde(default)]
pub struct Attaque {
    nom: String,
    degats: u32,
    cout: u8,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Hash)]
#[serde(default)]
pub struct Carte {
    nom: String,
    element: usize,
    pv: u32,
    niveau: u32,
    attaques: [Attaque; 2],
    texte: String,
    rarete: u8,
    image: String,
    graine: u64,
}

impl Default for Attaque {
    fn default() -> Self {
        Attaque { nom: String::new(), degats: 20, cout: 1 }
    }
}

impl Default for Carte {
    fn default() -> Self {
        Carte {
            nom: "Braisillon".into(),
            element: 0,
            pv: 70,
            niveau: 5,
            attaques: [Attaque { nom: "Étincelle".into(), degats: 20, cout: 1 }, Attaque { nom: "Tourbillon de braises".into(), degats: 60, cout: 3 }],
            texte: "Il dort roulé en boule près des cheminées. Sa queue brille plus fort quand il est content.".into(),
            rarete: 2,
            image: String::new(),
            graine: 7,
        }
    }
}

const SYLLABES: [&str; 24] = ["bra", "zi", "lon", "flo", "mou", "ki", "ra", "po", "tu", "gri", "neb", "sha", "vo", "lu", "dra", "pik", "o", "mi", "zor", "ta", "fu", "ny", "bel", "rok"];
const ATTAQUES: [&str; 16] = ["Charge", "Coup de queue", "Morsure", "Rayon", "Tempête", "Grand plongeon", "Griffe", "Cri perçant", "Pluie d'étoiles", "Coup de boule", "Danse", "Souffle", "Éclair", "Bouclier", "Racines", "Éboulement"];

impl Carte {
    fn hasard() -> Carte {
        let g = hasard(u64::MAX);
        let el = hasard(8) as usize;
        let mut nom: String = (0..2 + hasard(2)).map(|_| SYLLABES[hasard(24) as usize]).collect();
        if let Some(c) = nom.get_mut(0..1) {
            c.make_ascii_uppercase();
        }
        let a = |n: u64| ATTAQUES[(g >> n) as usize % ATTAQUES.len()];
        Carte {
            nom,
            element: el,
            pv: 40 + 10 * hasard(12) as u32,
            niveau: 1 + hasard(60) as u32,
            attaques: [Attaque { nom: a(3).into(), degats: 10 + 10 * hasard(4) as u32, cout: 1 }, Attaque { nom: format!("{} de {}", a(9), ELEMENTS[el].0.to_lowercase()), degats: 50 + 10 * hasard(8) as u32, cout: 2 + hasard(2) as u8 }],
            texte: String::new(),
            rarete: 1 + hasard(3) as u8,
            image: String::new(),
            graine: g,
        }
    }
}

/// Créature dessinée à partir d'une graine (corps, yeux, oreilles ou cornes, pattes, queue).
fn creature(img: &mut RgbaImage, x: f32, y: f32, l: f32, h: f32, el: usize, g: u64) {
    let b = |n: u32, m: u64| (g.rotate_left(n) % m) as f32;
    let c = ELEMENTS[el].1;
    let fonce = [c[0] / 2, c[1] / 2, c[2] / 2, 255];
    let corps = [c[0].saturating_add(30), c[1].saturating_add(30), c[2].saturating_add(30), 255];
    let ventre = [255, 245, 225, 255];
    let (cx, cy) = (x + l / 2.0, y + h * 0.58);
    let (rx, ry) = (l * (0.20 + b(5, 10) / 100.0), h * (0.22 + b(11, 8) / 100.0));
    // ombre au sol
    ellipse(img, cx, y + h * 0.9, rx * 1.1, h * 0.04, [0, 0, 0, 60]);
    // queue
    let cote = if b(17, 2) == 0.0 { 1.0 } else { -1.0 };
    for k in 0..6 {
        let t = k as f32 / 5.0;
        ellipse(img, cx + cote * (rx * 0.9 + t * l * 0.18), cy + ry * 0.3 - t * h * (0.1 + b(23, 20) / 100.0), l * 0.05 * (1.0 - t * 0.5), l * 0.05 * (1.0 - t * 0.5), fonce);
    }
    ellipse(img, cx + cote * (rx * 0.9 + l * 0.18), cy + ry * 0.3 - h * (0.1 + b(23, 20) / 100.0), l * 0.05, l * 0.05, [255, 220, 120, 255]);
    // pattes
    for s in [-1.0, 1.0] {
        ellipse(img, cx + s * rx * 0.55, cy + ry * 0.92, rx * 0.28, ry * 0.2, fonce);
    }
    // oreilles ou cornes
    let oreilles = b(29, 3) as u32;
    let tete_y = cy - ry * (0.75 + b(31, 20) / 100.0);
    let tete = rx * (0.65 + b(37, 25) / 100.0);
    for s in [-1.0, 1.0] {
        match oreilles {
            0 => ellipse(img, cx + s * tete * 0.6, tete_y - tete * 0.85, tete * 0.22, tete * 0.5, fonce),
            1 => {
                for k in 0..5 {
                    let t = k as f32 / 4.0;
                    ellipse(img, cx + s * tete * (0.45 + t * 0.35), tete_y - tete * (0.6 + t * 0.7), tete * 0.12 * (1.0 - t * 0.6), tete * 0.12 * (1.0 - t * 0.6), [245, 235, 210, 255]);
                }
            }
            _ => ellipse(img, cx + s * tete * 0.85, tete_y - tete * 0.55, tete * 0.35, tete * 0.3, fonce),
        }
    }
    // corps et tête
    ellipse(img, cx, cy, rx, ry, corps);
    ellipse(img, cx, cy + ry * 0.15, rx * 0.6, ry * 0.65, ventre);
    ellipse(img, cx, tete_y, tete, tete * 0.9, corps);
    // taches
    for k in 0..b(41, 4) as u32 {
        let a = (g.rotate_left(k * 7) % 628) as f32 / 100.0;
        ellipse(img, cx + a.cos() * rx * 0.7, cy + a.sin() * ry * 0.6, rx * 0.12, rx * 0.1, fonce);
    }
    // yeux
    let ecart = tete * (0.3 + b(43, 15) / 100.0);
    let oeil = tete * (0.18 + b(47, 12) / 100.0);
    for s in [-1.0, 1.0] {
        ellipse(img, cx + s * ecart, tete_y - tete * 0.05, oeil, oeil * 1.1, [255, 255, 255, 255]);
        ellipse(img, cx + s * ecart + oeil * 0.15, tete_y, oeil * 0.6, oeil * 0.7, [25, 25, 35, 255]);
        ellipse(img, cx + s * ecart + oeil * 0.3, tete_y - oeil * 0.3, oeil * 0.2, oeil * 0.2, [255, 255, 255, 255]);
        ellipse(img, cx + s * tete * 0.62, tete_y + tete * 0.35, tete * 0.12, tete * 0.07, [255, 140, 150, 150]);
    }
    // bouche
    ellipse(img, cx, tete_y + tete * 0.38, tete * 0.12, tete * 0.08, [90, 30, 40, 255]);
}

pub const CARTE_L: u32 = 744; // 63 × 88 mm à 300 points par pouce
pub const CARTE_H: u32 = 1039;

pub fn dessiner_carte(c: &Carte, photo: Option<&RgbaImage>, f: Option<&ab_glyph::FontVec>) -> RgbaImage {
    let (l, h) = (CARTE_L as f32, CARTE_H as f32);
    let (_, cadre, clair) = ELEMENTS[c.element.min(7)];
    let mut img = RgbaImage::from_pixel(CARTE_L, CARTE_H, Rgba([0, 0, 0, 0]));
    rect_arrondi(&mut img, 0.0, 0.0, l, h, 36.0, [30, 30, 36, 255]);
    rect_arrondi(&mut img, 18.0, 18.0, l - 36.0, h - 36.0, 26.0, [cadre[0], cadre[1], cadre[2], 255]);
    rect_arrondi(&mut img, 34.0, 34.0, l - 68.0, h - 68.0, 18.0, [clair[0], clair[1], clair[2], 255]);
    // illustration
    let (ix, iy, il, ih) = (60.0, 120.0, l - 120.0, 430.0);
    rect_arrondi(&mut img, ix - 8.0, iy - 8.0, il + 16.0, ih + 16.0, 10.0, [200, 170, 90, 255]);
    match photo {
        Some(p) => image::imageops::overlay(&mut img, &couvrir(p, il as u32, ih as u32), ix as i64, iy as i64),
        None => {
            for y in 0..ih as u32 {
                let t = y as f32 / ih;
                for x in 0..il as u32 {
                    let px = img.get_pixel_mut(ix as u32 + x, iy as u32 + y);
                    for k in 0..3 {
                        px[k] = (clair[k] as f32 * (1.0 - t * 0.5) + cadre[k] as f32 * t * 0.5) as u8;
                    }
                    px[3] = 255;
                }
            }
            creature(&mut img, ix, iy, il, ih, c.element.min(7), c.graine);
        }
    }
    // énergie de l'élément (rond en haut à droite)
    ellipse(&mut img, l - 85.0, 78.0, 26.0, 26.0, [255, 255, 255, 255]);
    ellipse(&mut img, l - 85.0, 78.0, 21.0, 21.0, [cadre[0], cadre[1], cadre[2], 255]);
    // cases d'attaques
    for k in 0..2 {
        let y = 600.0 + k as f32 * 120.0;
        rect_arrondi(&mut img, 52.0, y, l - 104.0, 100.0, 14.0, [255, 255, 255, 150]);
        for e in 0..c.attaques[k].cout.min(4) {
            ellipse(&mut img, 92.0 + e as f32 * 44.0, y + 50.0, 18.0, 18.0, [cadre[0], cadre[1], cadre[2], 255]);
        }
    }
    // rareté
    for k in 0..c.rarete.min(3) {
        let (sx, sy) = (l - 80.0 - k as f32 * 36.0, h - 70.0);
        ellipse(&mut img, sx, sy, 13.0, 13.0, [30, 30, 36, 255]);
        ellipse(&mut img, sx, sy, 8.0, 8.0, [255, 220, 90, 255]);
    }
    let Some(f) = f else { return img };
    let noir = [25, 25, 30];
    crate::creatif::ecrire(&mut img, f, 56.0, 60.0, 46.0, &c.nom, noir, None);
    let pv = format!("PV {}", c.pv);
    let lpv = crate::creatif::largeur(f, 40.0, &pv);
    crate::creatif::ecrire(&mut img, f, 40.0, l - 125.0 - lpv, 56.0, &pv, [180, 30, 30], None);
    let ligne = format!("Créature de type {} · niveau {}", ELEMENTS[c.element.min(7)].0, c.niveau);
    crate::creatif::ecrire(&mut img, f, 26.0, 64.0, 562.0, &ligne, [60, 60, 70], None);
    for k in 0..2 {
        let a = &c.attaques[k];
        if a.nom.trim().is_empty() {
            continue;
        }
        let y = 600.0 + k as f32 * 120.0;
        let x = 92.0 + a.cout.min(4) as f32 * 44.0;
        crate::creatif::ecrire(&mut img, f, 38.0, x, y + 28.0, &a.nom, noir, None);
        let d = a.degats.to_string();
        let ld = crate::creatif::largeur(f, 48.0, &d);
        crate::creatif::ecrire(&mut img, f, 48.0, l - 80.0 - ld, y + 22.0, &d, noir, None);
    }
    let mut y = 850.0;
    for li in couper(f, 26.0, &c.texte, l - 140.0).iter().take(4) {
        crate::creatif::ecrire(&mut img, f, 26.0, 66.0, y, li, [70, 60, 60], None);
        y += 32.0;
    }
    img
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Collection {
    cartes: Vec<Carte>,
    choisie: usize,
}

pub struct CartesCreatures {
    c: Collection,
    police: Option<Option<ab_glyph::FontVec>>,
    apercu: Option<(u64, egui::TextureHandle)>,
    photo: Option<(String, RgbaImage)>,
    message: String,
}

impl CartesCreatures {
    pub fn new() -> Self {
        let mut c: Collection = charger("cartes_creatures");
        if c.cartes.is_empty() {
            c.cartes.push(Carte::default());
        }
        CartesCreatures { c, police: None, apercu: None, photo: None, message: String::new() }
    }

    fn photo_de(&mut self, chemin: &str) -> Option<RgbaImage> {
        if chemin.is_empty() {
            return None;
        }
        if self.photo.as_ref().is_none_or(|p| p.0 != chemin) {
            self.photo = charger_image(chemin).map(|i| (chemin.to_string(), i));
        }
        self.photo.as_ref().map(|p| p.1.clone())
    }

    fn rendre(&mut self, k: usize) -> RgbaImage {
        let c = self.c.cartes[k].clone();
        let photo = self.photo_de(&c.image);
        let f = self.police.get_or_insert_with(|| crate::creatif::police(&["arialbd.ttf", "segoeuib.ttf", "DejaVuSans-Bold.ttf", "LiberationSans-Bold.ttf", "NotoSans-Bold.ttf"]));
        dessiner_carte(&c, photo.as_ref(), f.as_ref())
    }
}

impl Outil for CartesCreatures {
    fn nom(&self) -> &'static str {
        "🃏 Cartes de créatures"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Cartes de créatures");
        ui.weak("Invente tes propres créatures, leurs attaques et leur histoire, puis imprime-les pour jouer ou les échanger.");
        let n = self.c.cartes.len();
        self.c.choisie = self.c.choisie.min(n - 1);
        ui.horizontal_wrapped(|ui| {
            for k in 0..n {
                let nom = if self.c.cartes[k].nom.is_empty() { "?".to_string() } else { self.c.cartes[k].nom.clone() };
                ui.selectable_value(&mut self.c.choisie, k, nom);
            }
            if ui.button("➕ Nouvelle").clicked() {
                self.c.cartes.push(Carte::default());
                self.c.choisie = n;
            }
            if ui.button("🎲 Au hasard").clicked() {
                self.c.cartes.push(Carte::hasard());
                self.c.choisie = n;
            }
        });
        ui.separator();
        let k = self.c.choisie;
        let avant = self.c.cartes[k].clone();
        let mut supprimer = false;
        let large = ui.available_width() > 700.0;
        let mut formulaire = |ui: &mut egui::Ui, c: &mut Carte| {
            if ui.available_width() < 400.0 {
                ui.spacing_mut().slider_width = 110.0; // téléphone : la grille tient dans l'écran
            }
            egui::Grid::new("carte_creature").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Nom");
                ui.text_edit_singleline(&mut c.nom);
                ui.end_row();
                ui.label("Type");
                egui::ComboBox::from_id_salt("element").selected_text(ELEMENTS[c.element.min(7)].0).show_ui(ui, |ui| {
                    for (i, e) in ELEMENTS.iter().enumerate() {
                        ui.selectable_value(&mut c.element, i, e.0);
                    }
                });
                ui.end_row();
                ui.label("Points de vie");
                ui.add(egui::Slider::new(&mut c.pv, 10..=250).step_by(10.0));
                ui.end_row();
                ui.label("Niveau");
                ui.add(egui::Slider::new(&mut c.niveau, 1..=100));
                ui.end_row();
                for (i, a) in c.attaques.iter_mut().enumerate() {
                    ui.label(format!("Attaque {}", i + 1));
                    ui.vertical(|ui| {
                        ui.text_edit_singleline(&mut a.nom);
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::Slider::new(&mut a.degats, 0..=200).step_by(10.0).text("dégâts"));
                            if ui.available_size_before_wrap().x < 250.0 {
                                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
                            }
                            ui.add(egui::Slider::new(&mut a.cout, 0..=4).text("énergie"));
                        });
                    });
                    ui.end_row();
                }
                ui.label("Histoire");
                ui.add(egui::TextEdit::multiline(&mut c.texte).desired_rows(3));
                ui.end_row();
                ui.label("Rareté");
                ui.add(egui::Slider::new(&mut c.rarete, 1..=3).text("étoiles"));
                ui.end_row();
                ui.label("Dessin");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("🎲 Autre créature").clicked() {
                        c.graine = hasard(u64::MAX);
                        c.image.clear();
                    }
                    #[cfg(not(target_os = "android"))]
                    if ui.button("🖼 Mettre mon dessin ou une photo").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]).pick_file() {
                            c.image = p.to_string_lossy().into_owned();
                        }
                    }
                    if !c.image.is_empty() && ui.button("✖ Enlever l'image").clicked() {
                        c.image.clear();
                    }
                });
                ui.end_row();
            });
            if ui.small_button("🗑 Supprimer cette carte").clicked() {
                supprimer = true;
            }
        };
        let cle = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.c.cartes[k].hash(&mut h);
            h.finish()
        };
        if self.apercu.as_ref().is_none_or(|a| a.0 != cle) {
            let img = self.rendre(k);
            self.apercu = Some((cle, texture(ui.ctx(), "carte_creature", &img)));
        }
        let tex = self.apercu.as_ref().map(|a| a.1.id());
        let montrer = |ui: &mut egui::Ui, larg: f32| {
            if let Some(t) = tex {
                ui.image(egui::load::SizedTexture::new(t, Vec2::new(larg, larg * CARTE_H as f32 / CARTE_L as f32)));
            }
        };
        if large {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 340.0);
                    egui::ScrollArea::vertical().id_salt("form_carte").show(ui, |ui| formulaire(ui, &mut self.c.cartes[k]));
                });
                montrer(ui, 320.0);
            });
        } else {
            montrer(ui, (ui.available_width() * 0.8).min(340.0));
            formulaire(ui, &mut self.c.cartes[k]);
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button("💾 Enregistrer la carte en image").clicked() {
                let img = self.rendre(k);
                self.message = sauver(&img, &format!("carte {}.png", self.c.cartes[k].nom));
            }
            if ui.button("🖨 Planche de 9 cartes (A4)").clicked() {
                let mut page = RgbaImage::from_pixel(2480, 3508, Rgba([255, 255, 255, 255]));
                let (ox, oy) = ((2480 - 3 * CARTE_L) / 2, (3508 - 3 * CARTE_H) / 2);
                for i in 0..9 {
                    let img = self.rendre(i % self.c.cartes.len());
                    image::imageops::overlay(&mut page, &img, (ox + (i as u32 % 3) * CARTE_L) as i64, (oy + (i as u32 / 3) * CARTE_H) as i64);
                }
                self.message = sauver(&page, "planche de cartes.png");
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        ui.weak("La planche contient tes cartes à la suite (répétées si tu en as moins de 9), à la taille des vraies cartes : 6,3 × 8,8 cm.");
        if supprimer && self.c.cartes.len() > 1 {
            self.c.cartes.remove(k);
            self.c.choisie = k.saturating_sub(1);
            enregistrer("cartes_creatures", &self.c);
        } else if self.c.cartes[k] != avant {
            enregistrer("cartes_creatures", &self.c);
        }
    }
}

// ===================================================================================================
// 🏷 Planche de stickers (382)
// ===================================================================================================

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct ReglagesStickers {
    images: Vec<String>,
    taille_mm: f32,
    forme: usize,
    remplir: bool,
}

impl Default for ReglagesStickers {
    fn default() -> Self {
        ReglagesStickers { images: vec![], taille_mm: 50.0, forme: 0, remplir: true }
    }
}

const FORMES: [&str; 3] = ["⚪ Ronds", "▢ Carrés arrondis", "✂ Contour du dessin (PNG transparent)"];

/// Distance (en pixels, approchée) au pixel opaque le plus proche : deux passes de chanfrein.
fn distances(masque: &[bool], l: usize, h: usize) -> Vec<f32> {
    let mut d: Vec<f32> = masque.iter().map(|m| if *m { 0.0 } else { 1e9 }).collect();
    let (a, b) = (1.0, std::f32::consts::SQRT_2);
    for y in 0..h {
        for x in 0..l {
            let i = y * l + x;
            let mut v = d[i];
            if x > 0 { v = v.min(d[i - 1] + a); }
            if y > 0 {
                v = v.min(d[i - l] + a);
                if x > 0 { v = v.min(d[i - l - 1] + b); }
                if x + 1 < l { v = v.min(d[i - l + 1] + b); }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..l).rev() {
            let i = y * l + x;
            let mut v = d[i];
            if x + 1 < l { v = v.min(d[i + 1] + a); }
            if y + 1 < h {
                v = v.min(d[i + l] + a);
                if x + 1 < l { v = v.min(d[i + l + 1] + b); }
                if x > 0 { v = v.min(d[i + l - 1] + b); }
            }
            d[i] = v;
        }
    }
    d
}

/// Un sticker de `t` pixels de côté, avec bord blanc et trait de découpe gris.
pub fn sticker(src: &RgbaImage, t: u32, forme: usize) -> RgbaImage {
    let bord = (t as f32 * 0.05).max(6.0);
    let transparent = src.pixels().any(|p| p[3] < 128);
    let forme = if forme == 2 && !transparent { 1 } else { forme };
    let mut out = RgbaImage::from_pixel(t, t, Rgba([0, 0, 0, 0]));
    let tf = t as f32;
    if forme == 2 {
        let interieur = (tf - 2.0 * bord - 4.0) as u32;
        let e = (interieur as f32 / src.width() as f32).min(interieur as f32 / src.height() as f32);
        let (nl, nh) = (((src.width() as f32 * e) as u32).max(1), ((src.height() as f32 * e) as u32).max(1));
        let r = image::imageops::resize(src, nl, nh, image::imageops::FilterType::Triangle);
        let (ox, oy) = ((t - nl) / 2, (t - nh) / 2);
        let mut masque = vec![false; (t * t) as usize];
        for (x, y, p) in r.enumerate_pixels() {
            masque[((oy + y) * t + ox + x) as usize] = p[3] >= 128;
        }
        let d = distances(&masque, t as usize, t as usize);
        for (i, v) in d.iter().enumerate() {
            let p = out.get_pixel_mut(i as u32 % t, i as u32 / t);
            if *v <= bord {
                *p = Rgba([255, 255, 255, 255]);
            } else if *v <= bord + 2.5 {
                *p = Rgba([170, 170, 170, 255]);
            }
        }
        image::imageops::overlay(&mut out, &r, ox as i64, oy as i64);
    } else {
        let rayon = if forme == 0 { tf / 2.0 } else { tf * 0.18 };
        rect_arrondi(&mut out, 0.0, 0.0, tf, tf, rayon, [170, 170, 170, 255]);
        rect_arrondi(&mut out, 2.5, 2.5, tf - 5.0, tf - 5.0, rayon - 2.5, [255, 255, 255, 255]);
        let i = (tf - 2.0 * bord) as u32;
        let photo = couvrir(src, i, i);
        let r_int = (rayon - bord).max(1.0);
        for (x, y, p) in photo.enumerate_pixels() {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let s = i as f32;
            let dx = (r_int - fx).max(fx - (s - r_int)).max(0.0);
            let dy = (r_int - fy).max(fy - (s - r_int)).max(0.0);
            let a = (r_int - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) * p[3] as f32 / 255.0;
            if a > 0.0 {
                melanger(out.get_pixel_mut(x + bord as u32, y + bord as u32), [p[0], p[1], p[2], 255], a);
            }
        }
    }
    out
}

/// Page A4 à 300 points par pouce, stickers rangés en lignes.
pub fn planche(images: &[RgbaImage], taille_mm: f32, forme: usize, remplir: bool) -> RgbaImage {
    let mut page = RgbaImage::from_pixel(2480, 3508, Rgba([255, 255, 255, 255]));
    if images.is_empty() {
        return page;
    }
    let t = (taille_mm / 25.4 * 300.0) as u32;
    let ecart = 40u32;
    let marge = 120u32;
    let par_ligne = ((2480 - 2 * marge + ecart) / (t + ecart)).max(1);
    let lignes = ((3508 - 2 * marge + ecart) / (t + ecart)).max(1);
    let total = if remplir { par_ligne * lignes } else { (images.len() as u32).min(par_ligne * lignes) };
    let faits: Vec<RgbaImage> = images.iter().map(|i| sticker(i, t, forme)).collect();
    let ox = (2480 - par_ligne * (t + ecart) + ecart) / 2;
    for k in 0..total {
        let (x, y) = (ox + (k % par_ligne) * (t + ecart), marge + (k / par_ligne) * (t + ecart));
        image::imageops::overlay(&mut page, &faits[k as usize % faits.len()], x as i64, y as i64);
    }
    page
}

pub struct Stickers {
    r: ReglagesStickers,
    apercu: Option<egui::TextureHandle>,
    sale: bool,
    message: String,
}

impl Stickers {
    pub fn new() -> Self {
        Stickers { r: charger("stickers"), apercu: None, sale: true, message: String::new() }
    }

    fn page(&self) -> RgbaImage {
        let imgs: Vec<RgbaImage> = self.r.images.iter().filter_map(|p| charger_image(p)).collect();
        planche(&imgs, self.r.taille_mm, self.r.forme, self.r.remplir)
    }
}

impl Outil for Stickers {
    fn nom(&self) -> &'static str {
        "🏷 Planche de stickers"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Planche de stickers à imprimer");
        ui.weak("Choisis des images : elles sont rangées sur une page A4 avec un bord blanc et un trait gris pour savoir où découper. Imprime sur du papier autocollant.");
        let avant = self.r.clone();
        ui.horizontal_wrapped(|ui| {
            if ui.button("🖼 Ajouter des images").clicked() {
                if let Some(v) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]).pick_files() {
                    self.r.images.extend(v.iter().map(|p| p.to_string_lossy().into_owned()));
                }
            }
            if !self.r.images.is_empty() && ui.button("🧹 Tout enlever").clicked() {
                self.r.images.clear();
            }
        });
        let mut enlever = None;
        for (i, p) in self.r.images.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.small_button("✖").clicked() {
                    enlever = Some(i);
                }
                ui.label(Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
            });
        }
        if let Some(i) = enlever {
            self.r.images.remove(i);
        }
        ui.horizontal_wrapped(|ui| {
            for (i, f) in FORMES.iter().enumerate() {
                ui.selectable_value(&mut self.r.forme, i, *f);
            }
        });
        ui.add(egui::Slider::new(&mut self.r.taille_mm, 20.0..=100.0).step_by(5.0).text("mm de large"));
        ui.checkbox(&mut self.r.remplir, "Remplir toute la page (répéter les images)");
        if self.r != avant {
            enregistrer("stickers", &self.r);
            self.sale = true;
        }
        if self.sale {
            self.sale = false;
            let p = self.page();
            let petit = image::imageops::resize(&p, 496, 702, image::imageops::FilterType::Triangle);
            self.apercu = Some(texture(ui.ctx(), "stickers", &petit));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("💾 Enregistrer la page (PNG)").clicked() {
                let p = self.page();
                self.message = sauver(&p, "stickers.png");
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        ui.weak("À l'impression, choisis « taille réelle » (100 %) pour que les stickers aient la bonne taille.");
        if let Some(t) = &self.apercu {
            let l = ui.available_width().min(420.0);
            ui.image(egui::load::SizedTexture::new(t.id(), Vec2::new(l, l * 3508.0 / 2480.0)));
        }
    }
}

// ===================================================================================================
// ⏳ Dessin au sable (385)
// ===================================================================================================

const SL: usize = 240;
const SH: usize = 160;

#[derive(Clone, Copy, PartialEq)]
enum Grain {
    Vide,
    Sable([u8; 3]),
    Eau([u8; 3]),
    Pierre([u8; 3]),
}

pub struct Sable {
    grille: Vec<Grain>,
    matiere: usize,
    couleur: [u8; 3],
    arc_en_ciel: bool,
    teinte: f32,
    pinceau: f32,
    pause: bool,
    tex: Option<egui::TextureHandle>,
    tour: u64,
    message: String,
}

fn teinte(h: f32) -> [u8; 3] {
    let c = Color32::from(egui::ecolor::Hsva::new(h.fract(), 0.75, 0.95, 1.0));
    [c.r(), c.g(), c.b()]
}

impl Sable {
    pub fn new() -> Self {
        Sable { grille: vec![Grain::Vide; SL * SH], matiere: 0, couleur: [230, 190, 110], arc_en_ciel: true, teinte: 0.0, pinceau: 3.0, pause: false, tex: None, tour: 0, message: String::new() }
    }

    fn poser(&mut self, cx: f32, cy: f32) {
        let r = self.pinceau;
        for dy in -(r as i32)..=r as i32 {
            for dx in -(r as i32)..=r as i32 {
                if (dx * dx + dy * dy) as f32 > r * r {
                    continue;
                }
                let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                if x < 0 || y < 0 || x >= SL as i32 || y >= SH as i32 {
                    continue;
                }
                let i = y as usize * SL + x as usize;
                let base = if self.arc_en_ciel { teinte(self.teinte) } else { self.couleur };
                let v = hasard(30) as i16 - 15;
                let c = base.map(|k| (k as i16 + v).clamp(0, 255) as u8);
                match self.matiere {
                    0 if self.grille[i] == Grain::Vide && hasard(3) == 0 => self.grille[i] = Grain::Sable(c),
                    1 if self.grille[i] == Grain::Vide && hasard(2) == 0 => self.grille[i] = Grain::Eau([40, 110, 220].map(|k: u8| (k as i16 + v / 2).clamp(0, 255) as u8)),
                    2 => self.grille[i] = Grain::Pierre([110, 105, 100].map(|k: u8| (k as i16 + v / 2).clamp(0, 255) as u8)),
                    3 => self.grille[i] = Grain::Vide,
                    _ => {}
                }
            }
        }
        if self.arc_en_ciel {
            self.teinte += 0.002;
        }
    }

    fn avancer(&mut self) {
        self.tour += 1;
        let g = &mut self.grille;
        for y in (0..SH - 1).rev() {
            let gauche_dabord = (self.tour + y as u64) % 2 == 0;
            for k in 0..SL {
                let x = if gauche_dabord { k } else { SL - 1 - k };
                let i = y * SL + x;
                let bas = i + SL;
                match g[i] {
                    Grain::Sable(_) => {
                        if matches!(g[bas], Grain::Vide | Grain::Eau(_)) {
                            g.swap(i, bas);
                        } else {
                            let s: i32 = if hasard(2) == 0 { -1 } else { 1 };
                            for d in [s, -s] {
                                let nx = x as i32 + d;
                                if nx >= 0 && (nx as usize) < SL && matches!(g[bas - x + nx as usize], Grain::Vide | Grain::Eau(_)) {
                                    g.swap(i, bas - x + nx as usize);
                                    break;
                                }
                            }
                        }
                    }
                    Grain::Eau(_) => {
                        if g[bas] == Grain::Vide {
                            g.swap(i, bas);
                        } else {
                            let s: i32 = if hasard(2) == 0 { -1 } else { 1 };
                            let mut bouge = false;
                            for d in [s, -s] {
                                let nx = x as i32 + d;
                                if nx >= 0 && (nx as usize) < SL && g[bas - x + nx as usize] == Grain::Vide {
                                    g.swap(i, bas - x + nx as usize);
                                    bouge = true;
                                    break;
                                }
                            }
                            if !bouge {
                                for d in [s, -s] {
                                    let nx = x as i32 + d;
                                    if nx >= 0 && (nx as usize) < SL && g[i - x + nx as usize] == Grain::Vide {
                                        g.swap(i, i - x + nx as usize);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn image(&self, zoom: u32) -> RgbaImage {
        let fond = [24u8, 22, 30];
        RgbaImage::from_fn(SL as u32 * zoom, SH as u32 * zoom, |x, y| {
            let c = match self.grille[(y / zoom) as usize * SL + (x / zoom) as usize] {
                Grain::Vide => fond,
                Grain::Sable(c) | Grain::Eau(c) | Grain::Pierre(c) => c,
            };
            Rgba([c[0], c[1], c[2], 255])
        })
    }
}

impl Outil for Sable {
    fn nom(&self) -> &'static str {
        "⏳ Dessin au sable"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dessin au sable");
        ui.weak("Dessine avec du sable de couleur qui tombe et s'entasse. Fais des couches comme dans une bouteille de sable !");
        ui.horizontal_wrapped(|ui| {
            for (i, m) in ["🏖 Sable", "💧 Eau", "🪨 Pierre", "🧽 Gomme"].iter().enumerate() {
                ui.selectable_value(&mut self.matiere, i, *m);
            }
            ui.separator();
            ui.checkbox(&mut self.arc_en_ciel, "🌈 Arc-en-ciel");
            if !self.arc_en_ciel {
                ui.color_edit_button_srgb(&mut self.couleur);
            }
            if ui.available_size_before_wrap().x < 250.0 {
                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
            }
            ui.add(egui::Slider::new(&mut self.pinceau, 1.0..=10.0).text("pinceau"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.toggle_value(&mut self.pause, "⏸ Pause");
            if ui.button("🧹 Tout effacer").clicked() {
                self.grille.iter_mut().for_each(|g| *g = Grain::Vide);
            }
            if ui.button("🫙 Faire une bouteille").clicked() {
                for y in 20..SH {
                    for x in [SL / 2 - 60, SL / 2 + 60] {
                        self.grille[y * SL + x] = Grain::Pierre([200, 220, 230]);
                        self.grille[y * SL + x + 1] = Grain::Pierre([200, 220, 230]);
                    }
                }
            }
            if ui.button("💾 Enregistrer l'image").clicked() {
                self.message = sauver(&self.image(4), "dessin au sable.png");
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        let l = ui.available_width().min(ui.available_height() * SL as f32 / SH as f32).max(200.0);
        let (rect, rep) = ui.allocate_exact_size(Vec2::new(l, l * SH as f32 / SL as f32), Sense::click_and_drag());
        if let Some(p) = rep.interact_pointer_pos() {
            if rep.is_pointer_button_down_on() || rep.clicked() {
                let (gx, gy) = ((p.x - rect.left()) / rect.width() * SL as f32, (p.y - rect.top()) / rect.height() * SH as f32);
                self.poser(gx, gy);
            }
        }
        if !self.pause {
            self.avancer();
            self.avancer();
        }
        let img = self.image(1);
        let ci = egui::ColorImage::from_rgba_unmultiplied([SL, SH], img.as_raw());
        match &mut self.tex {
            Some(t) => t.set(ci, egui::TextureOptions::NEAREST),
            None => self.tex = Some(ui.ctx().load_texture("sable", ci, egui::TextureOptions::NEAREST)),
        }
        if let Some(t) = &self.tex {
            ui.painter().image(t.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        ui.label(RichText::new("Astuce : la pierre ne tombe pas, elle sert à faire des murs. L'eau coule sous le sable.").small().weak());
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carte_et_stickers() {
        let img = dessiner_carte(&Carte::hasard(), None, None);
        assert_eq!((img.width(), img.height()), (CARTE_L, CARTE_H));
        let src = RgbaImage::from_fn(80, 60, |x, _| if x < 40 { Rgba([255, 0, 0, 255]) } else { Rgba([0, 0, 0, 0]) });
        for f in 0..3 {
            assert_eq!(sticker(&src, 200, f).width(), 200);
        }
        assert_eq!(planche(&[src], 40.0, 2, true).width(), 2480);
    }

    #[test]
    fn le_sable_tombe() {
        let mut s = Sable::new();
        s.grille[0] = Grain::Sable([1, 2, 3]);
        for _ in 0..SH * 2 {
            s.avancer();
        }
        assert!(matches!(s.grille[(SH - 1) * SL], Grain::Sable(_)));
    }
}
