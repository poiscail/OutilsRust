//! Atelier photo : photos floues et captures d'écran inutiles (733, 738), filigrane (743), photo sombre (746),
//! yeux rouges (747), fonds d'écran à partir de tes photos (765), film souvenir de l'année (737).
use crate::outil::{base, charger, enregistrer, Cat, Outil};
use eframe::egui::{self, RichText, Sense, Vec2};
use image::{GrayImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

const EXT: [&str; 5] = ["jpg", "jpeg", "png", "webp", "bmp"];

fn est_image(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXT.contains(&e.to_lowercase().as_str()))
}

fn images_de(d: &Path, max: usize) -> Vec<PathBuf> {
    let mut v = vec![];
    let mut pile = vec![d.to_path_buf()];
    while let Some(x) = pile.pop() {
        for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                pile.push(p);
            } else if est_image(&p) {
                v.push(p);
                if v.len() >= max {
                    return v;
                }
            }
        }
    }
    v
}

fn texture(ctx: &egui::Context, nom: &str, img: &RgbaImage) -> egui::TextureHandle {
    ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
}

/// Netteté : variance du laplacien sur l'image en gris (petite valeur = photo floue).
pub fn nettete(g: &GrayImage) -> f32 {
    let (w, h) = g.dimensions();
    if w < 3 || h < 3 {
        return 0.0;
    }
    let (mut s, mut s2, mut n) = (0f64, 0f64, 0f64);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let v = |dx: i32, dy: i32| g.get_pixel((x as i32 + dx) as u32, (y as i32 + dy) as u32)[0] as f64;
            let l = v(-1, 0) + v(1, 0) + v(0, -1) + v(0, 1) - 4.0 * v(0, 0);
            s += l;
            s2 += l * l;
            n += 1.0;
        }
    }
    let m = s / n;
    (s2 / n - m * m) as f32
}

/// Ressemble à une capture d'écran : nom typique, ou PNG sans informations d'appareil photo.
pub fn est_capture(p: &Path, a_exif: bool) -> bool {
    let n = p.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let nom = ["screenshot", "capture", "screen shot", "screen_shot", "snip", "écran"].iter().any(|m| n.contains(m));
    let png = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
    nom || (png && !a_exif)
}

fn a_exif(p: &Path) -> bool {
    std::fs::File::open(p).ok().and_then(|f| exif::Reader::new().read_from_container(&mut std::io::BufReader::new(f)).ok()).is_some_and(|e| e.get_field(exif::Tag::Make, exif::In::PRIMARY).is_some())
}

/// Recadre pour remplir exactement l × h.
fn couvrir(img: &RgbaImage, l: u32, h: u32) -> RgbaImage {
    let e = (l as f32 / img.width() as f32).max(h as f32 / img.height() as f32);
    let (nl, nh) = (((img.width() as f32 * e).ceil() as u32).max(l), ((img.height() as f32 * e).ceil() as u32).max(h));
    let r = image::imageops::resize(img, nl, nh, image::imageops::FilterType::Triangle);
    image::imageops::crop_imm(&r, (nl - l) / 2, (nh - h) / 2, l, h).to_image()
}

/// Rentre entièrement dans l × h.
fn contenir(img: &RgbaImage, l: u32, h: u32) -> RgbaImage {
    let e = (l as f32 / img.width() as f32).min(h as f32 / img.height() as f32);
    image::imageops::resize(img, ((img.width() as f32 * e) as u32).max(1), ((img.height() as f32 * e) as u32).max(1), image::imageops::FilterType::Triangle)
}

/// Fond flou (photo agrandie et floutée) avec la photo entière au centre.
fn cadre_flou(img: &RgbaImage, l: u32, h: u32) -> RgbaImage {
    let petit = couvrir(img, l / 16, h / 16);
    let mut fond = image::imageops::resize(&image::imageops::blur(&petit, 2.0), l, h, image::imageops::FilterType::Triangle);
    for p in fond.pixels_mut() {
        for k in 0..3 {
            p[k] = (p[k] as f32 * 0.55) as u8;
        }
    }
    let c = contenir(img, l, h);
    image::imageops::overlay(&mut fond, &c, ((l - c.width()) / 2) as i64, ((h - c.height()) / 2) as i64);
    fond
}

fn sauver_jpeg(img: &RgbaImage, p: &Path) -> Result<(), String> {
    let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    let f = std::fs::File::create(p).map_err(|e| e.to_string())?;
    image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 92).encode_image(&rgb).map_err(|e| e.to_string())
}

fn a_cote(p: &Path, suffixe: &str) -> PathBuf {
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    p.with_file_name(format!("{stem}_{suffixe}.jpg"))
}

// ---------------------------------------------------------------------------------------------------
// Retouches
// ---------------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Retouche {
    pub auto: bool,
    pub ombres: f32,
    pub contraste: f32,
    pub couleurs: f32,
    pub filigrane: String,
    pub taille: f32,
    pub position: usize,
    pub opacite: f32,
    pub noir: bool,
}

impl Default for Retouche {
    fn default() -> Self {
        Retouche { auto: false, ombres: 0.0, contraste: 0.0, couleurs: 0.0, filigrane: String::new(), taille: 4.0, position: 8, opacite: 0.6, noir: false }
    }
}

const POSITIONS: [&str; 10] = ["↖", "⬆", "↗", "⬅", "⏺", "➡", "↙", "⬇", "↘", "▦ partout"];

/// Étire les niveaux (1 % le plus sombre → noir, 1 % le plus clair → blanc).
fn niveaux_auto(img: &mut RgbaImage) {
    let mut h = [0u32; 256];
    for p in img.pixels() {
        h[((p[0] as u32 * 3 + p[1] as u32 * 6 + p[2] as u32) / 10) as usize] += 1;
    }
    let total: u32 = h.iter().sum();
    let (mut bas, mut haut, mut c) = (0usize, 255usize, 0u32);
    for (i, n) in h.iter().enumerate() {
        c += n;
        if c > total / 100 {
            bas = i;
            break;
        }
    }
    c = 0;
    for (i, n) in h.iter().enumerate().rev() {
        c += n;
        if c > total / 100 {
            haut = i;
            break;
        }
    }
    if haut <= bas + 10 {
        return;
    }
    let e = 255.0 / (haut - bas) as f32;
    for p in img.pixels_mut() {
        for k in 0..3 {
            p[k] = ((p[k] as f32 - bas as f32) * e).clamp(0.0, 255.0) as u8;
        }
    }
}

pub fn retoucher(img: &mut RgbaImage, r: &Retouche, yeux: &[(f32, f32, f32)], police: Option<&ab_glyph::FontVec>) {
    if r.auto {
        niveaux_auto(img);
    }
    if r.ombres != 0.0 || r.contraste != 0.0 || r.couleurs != 0.0 {
        let g = 1.0 / (1.0 + r.ombres);
        let lut: Vec<u8> = (0..256).map(|v| {
            let x = (v as f32 / 255.0).powf(g);
            let x = (x - 0.5) * (1.0 + r.contraste) + 0.5;
            (x.clamp(0.0, 1.0) * 255.0) as u8
        }).collect();
        for p in img.pixels_mut() {
            let mut c = [lut[p[0] as usize] as f32, lut[p[1] as usize] as f32, lut[p[2] as usize] as f32];
            if r.couleurs != 0.0 {
                let l = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
                for v in &mut c {
                    *v = l + (*v - l) * (1.0 + r.couleurs);
                }
            }
            for k in 0..3 {
                p[k] = c[k].clamp(0.0, 255.0) as u8;
            }
        }
    }
    // yeux rouges : coordonnées entre 0 et 1, rayon en fraction de la largeur
    let (w, h) = img.dimensions();
    for (cx, cy, rr) in yeux {
        let (cx, cy, rr) = (cx * w as f32, cy * h as f32, rr * w as f32);
        for y in ((cy - rr) as i32).max(0)..((cy + rr) as i32 + 1).min(h as i32) {
            for x in ((cx - rr) as i32).max(0)..((cx + rr) as i32 + 1).min(w as i32) {
                if ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() > rr {
                    continue;
                }
                let p = img.get_pixel_mut(x as u32, y as u32);
                let (rv, gv, bv) = (p[0] as f32, p[1] as f32, p[2] as f32);
                if rv > 60.0 && rv > 1.4 * gv.max(bv) {
                    p[0] = ((gv + bv) / 2.0) as u8;
                }
            }
        }
    }
    if let (Some(f), false) = (police, r.filigrane.trim().is_empty()) {
        filigrane(img, f, r);
    }
}

fn filigrane(img: &mut RgbaImage, f: &ab_glyph::FontVec, r: &Retouche) {
    let (w, h) = img.dimensions();
    let t = (w.min(h) as f32 * r.taille / 100.0).max(10.0);
    let txt = r.filigrane.trim();
    let lt = crate::creatif::largeur(f, t, txt);
    let marge = t * 0.8;
    let mut places = vec![];
    if r.position == 9 {
        let (pasx, pasy) = (lt + t * 3.0, t * 4.0);
        let mut y = t;
        let mut ligne = 0;
        while y < h as f32 {
            let mut x = if ligne % 2 == 0 { t } else { t - pasx / 2.0 };
            while x < w as f32 {
                places.push((x, y));
                x += pasx;
            }
            y += pasy;
            ligne += 1;
        }
    } else {
        let (col, lig) = (r.position % 3, r.position / 3);
        let x = [marge, (w as f32 - lt) / 2.0, w as f32 - lt - marge][col];
        let y = [marge, (h as f32 - t) / 2.0, h as f32 - t * 1.3 - marge][lig];
        places.push((x, y));
    }
    let mut calque = RgbaImage::new(w, h);
    let (c, ombre) = if r.noir { ([20, 20, 20], [255, 255, 255]) } else { ([255, 255, 255], [0, 0, 0]) };
    for (x, y) in &places {
        crate::creatif::ecrire(&mut calque, f, t, *x, *y, txt, ombre, Some((ombre, (t / 18.0).max(1.0) as i32)));
        crate::creatif::ecrire(&mut calque, f, t, *x, *y, txt, c, None);
    }
    for (p, q) in img.pixels_mut().zip(calque.pixels()) {
        if q[3] > 0 {
            let a = q[3] as f32 / 255.0 * r.opacite;
            for k in 0..3 {
                p[k] = (p[k] as f32 * (1.0 - a) + q[k] as f32 * a) as u8;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Fonds d'écran
// ---------------------------------------------------------------------------------------------------

fn taille_ecran() -> (u32, u32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    let (l, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    if l > 0 && h > 0 { (l as u32, h as u32) } else { (1920, 1080) }
}

pub fn fond(photos: &[RgbaImage], mode: usize, l: u32, h: u32) -> RgbaImage {
    if photos.is_empty() {
        return RgbaImage::from_pixel(l, h, Rgba([30, 30, 36, 255]));
    }
    match mode {
        0 => couvrir(&photos[0], l, h),
        1 => {
            let n = photos.len().min(12);
            let cols = ((n as f32 * l as f32 / h as f32).sqrt().ceil() as u32).max(1);
            let lignes = (n as u32).div_ceil(cols);
            let (cl, ch) = (l / cols, h / lignes);
            let mut out = RgbaImage::from_pixel(l, h, Rgba([20, 20, 24, 255]));
            for i in 0..(cols * lignes) {
                let p = &photos[i as usize % n];
                let c = couvrir(p, cl - 4, ch - 4);
                image::imageops::overlay(&mut out, &c, ((i % cols) * cl + 2) as i64, ((i / cols) * ch + 2) as i64);
            }
            out
        }
        _ => {
            let mut out = cadre_flou(&photos[0], l, h);
            let n = photos.len().min(6);
            let t = (h as f32 * 0.38) as u32;
            for i in 0..n {
                let ph = couvrir(&photos[i], t, t);
                let (bx, by) = ((t / 14).max(6), (t / 5).max(10));
                let mut carte = RgbaImage::from_pixel(t + 2 * bx, t + bx + by, Rgba([250, 250, 246, 255]));
                image::imageops::overlay(&mut carte, &ph, bx as i64, bx as i64);
                let g = (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let x = (l as f32 * 0.05 + ((g >> 8) % 1000) as f32 / 1000.0 * (l as f32 * 0.9 - carte.width() as f32)) as i64;
                let y = (h as f32 * 0.05 + ((g >> 24) % 1000) as f32 / 1000.0 * (h as f32 * 0.9 - carte.height() as f32)) as i64;
                // ombre
                for yy in 0..carte.height() as i64 {
                    for xx in 0..carte.width() as i64 {
                        let (px, py) = (x + xx + 8, y + yy + 10);
                        if px >= 0 && py >= 0 && (px as u32) < l && (py as u32) < h {
                            let p = out.get_pixel_mut(px as u32, py as u32);
                            for k in 0..3 {
                                p[k] = (p[k] as f32 * 0.6) as u8;
                            }
                        }
                    }
                }
                image::imageops::overlay(&mut out, &carte, x, y);
            }
            out
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Film de l'année
// ---------------------------------------------------------------------------------------------------

const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

fn date_de(p: &Path) -> Option<(i32, u32, String)> {
    let d = crate::images::date_exif(p).or_else(|| {
        let t = std::fs::metadata(p).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
        let (a, m, j) = crate::pressepapiers::civil(t / 86400);
        Some(format!("{a:04}-{m:02}-{j:02} 00.00.00"))
    })?;
    let a = d.get(0..4)?.parse().ok()?;
    let m = d.get(5..7)?.parse().ok()?;
    Some((a, m, d))
}

fn film(dossier: PathBuf, annee: i32, secondes: f32, musique: Option<PathBuf>, police: Option<Arc<ab_glyph::FontVec>>, msg: Arc<Mutex<String>>) -> Result<PathBuf, String> {
    let dire = |t: String| *msg.lock().unwrap() = t;
    dire("Recherche des photos de l'année…".into());
    let mut v: Vec<(String, u32, PathBuf)> = images_de(&dossier, 50_000).into_iter().filter_map(|p| {
        let (a, m, d) = date_de(&p)?;
        (a == annee).then_some((d, m, p))
    }).collect();
    if v.is_empty() {
        return Err(format!("Aucune photo de {annee} dans ce dossier."));
    }
    v.sort();
    let max = 150;
    let choix: Vec<&(String, u32, PathBuf)> = if v.len() > max { (0..max).map(|i| &v[i * v.len() / max]).collect() } else { v.iter().collect() };
    let tmp = base().join("film_annee");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let (l, h) = (1920u32, 1080u32);
    let mut titre = RgbaImage::from_pixel(l, h, Rgba([18, 18, 26, 255]));
    if let Some(f) = &police {
        let t = format!("Souvenirs {annee}");
        let lt = crate::creatif::largeur(f, 130.0, &t);
        crate::creatif::ecrire(&mut titre, f, 130.0, (l as f32 - lt) / 2.0, 400.0, &t, [255, 230, 170], None);
        let s = format!("{} photos", v.len());
        let ls = crate::creatif::largeur(f, 50.0, &s);
        crate::creatif::ecrire(&mut titre, f, 50.0, (l as f32 - ls) / 2.0, 580.0, &s, [200, 200, 210], None);
    }
    sauver_jpeg(&titre, &tmp.join("0000.jpg"))?;
    let fait = AtomicUsize::new(0);
    let total = choix.len();
    std::thread::scope(|s| {
        let fils = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
        for k in 0..fils {
            let (choix, tmp, police, fait, msg) = (&choix, &tmp, &police, &fait, &msg);
            s.spawn(move || {
                for (i, (_, m, p)) in choix.iter().enumerate().skip(k).step_by(fils) {
                    let Ok(img) = image::open(p) else { continue };
                    let mut c = cadre_flou(&img.to_rgba8(), l, h);
                    if let Some(f) = police {
                        let t = format!("{} {annee}", MOIS[(*m as usize).clamp(1, 12) - 1]);
                        crate::creatif::ecrire(&mut c, f, 44.0, 50.0, h as f32 - 90.0, &t, [255, 255, 255], Some(([0, 0, 0], 2)));
                    }
                    let _ = sauver_jpeg(&c, &tmp.join(format!("{:04}.jpg", i + 1)));
                    let n = fait.fetch_add(1, Relaxed) + 1;
                    *msg.lock().unwrap() = format!("Préparation des images : {n}/{total}");
                }
            });
        }
    });
    // numérotation continue (une photo illisible laisse un trou)
    let mut fichiers: Vec<PathBuf> = std::fs::read_dir(&tmp).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).collect();
    fichiers.sort();
    for (i, f) in fichiers.iter().enumerate() {
        let _ = std::fs::rename(f, tmp.join(format!("i{i:04}.jpg")));
    }
    dire("Montage de la vidéo avec ffmpeg…".into());
    let videos = std::env::var("USERPROFILE").map(|u| PathBuf::from(u).join("Videos")).unwrap_or_else(|_| base());
    let _ = std::fs::create_dir_all(&videos);
    let sortie = videos.join(format!("Souvenirs {annee}.mp4"));
    let mut c = crate::createur::ffmpeg()?;
    c.args(["-y", "-framerate", &format!("{:.4}", 1.0 / secondes), "-i"]).arg(tmp.join("i%04d.jpg"));
    if let Some(m) = &musique {
        c.args(["-stream_loop", "-1", "-i"]).arg(m);
    }
    c.args(["-vf", "fps=30,format=yuv420p", "-c:v", "libx264", "-preset", "veryfast", "-crf", "23"]);
    if musique.is_some() {
        c.args(["-c:a", "aac", "-b:a", "160k", "-shortest", "-af", &format!("afade=t=out:st={:.1}:d=3", (fichiers.len() as f32 * secondes - 3.0).max(0.0))]);
    }
    c.arg(&sortie);
    let o = c.output().map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&tmp);
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("ffmpeg a échoué").to_string());
    }
    Ok(sortie)
}

// ---------------------------------------------------------------------------------------------------
// L'outil
// ---------------------------------------------------------------------------------------------------

struct Trouvee {
    chemin: PathBuf,
    nettete: f32,
    capture: bool,
    taille: u64,
    vignette: RgbaImage,
    coche: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct Reglages {
    retouche: Retouche,
    seuil: f32,
    secondes: f32,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages { retouche: Retouche::default(), seuil: 40.0, secondes: 3.0 }
    }
}

pub struct AtelierPhoto {
    onglet: usize,
    r: Reglages,
    // tri
    trouvees: Arc<Mutex<Vec<Trouvee>>>,
    progression: Arc<(AtomicUsize, AtomicUsize)>,
    tri_en_cours: Arc<AtomicBool>,
    voir_captures: bool,
    vignettes: HashMap<PathBuf, egui::TextureHandle>,
    // retouche
    source: Option<(PathBuf, RgbaImage)>,
    apercu: Option<(u64, egui::TextureHandle)>,
    yeux: Vec<(f32, f32, f32)>,
    mode_yeux: bool,
    police: Option<Option<Arc<ab_glyph::FontVec>>>,
    // fonds
    photos_fond: Vec<PathBuf>,
    mode_fond: usize,
    fond_fait: Option<(RgbaImage, egui::TextureHandle)>,
    // film
    dossier_film: Option<PathBuf>,
    annee: i32,
    musique: Option<PathBuf>,
    film_msg: Arc<Mutex<String>>,
    film_en_cours: Arc<AtomicBool>,
    film_fait: Arc<Mutex<Option<PathBuf>>>,
    message: String,
}

impl AtelierPhoto {
    pub fn new() -> Self {
        let annee = {
            let t = crate::pressepapiers::maintenant_utc() + crate::pressepapiers::decalage();
            crate::pressepapiers::civil(t / 86400).0 as i32
        };
        AtelierPhoto {
            onglet: 0,
            r: charger("atelier_photo"),
            trouvees: Arc::default(),
            progression: Arc::default(),
            tri_en_cours: Arc::default(),
            voir_captures: false,
            vignettes: HashMap::new(),
            source: None,
            apercu: None,
            yeux: vec![],
            mode_yeux: false,
            police: None,
            photos_fond: vec![],
            mode_fond: 2,
            fond_fait: None,
            dossier_film: None,
            annee,
            musique: None,
            film_msg: Arc::default(),
            film_en_cours: Arc::default(),
            film_fait: Arc::default(),
            message: String::new(),
        }
    }

    fn police(&mut self) -> Option<Arc<ab_glyph::FontVec>> {
        self.police.get_or_insert_with(|| crate::creatif::police(&["segoeuib.ttf", "arialbd.ttf", "DejaVuSans-Bold.ttf"]).map(Arc::new)).clone()
    }

    fn analyser(&self, d: PathBuf) {
        self.trouvees.lock().unwrap().clear();
        self.tri_en_cours.store(true, Relaxed);
        let (t, pr, fin) = (self.trouvees.clone(), self.progression.clone(), self.tri_en_cours.clone());
        std::thread::spawn(move || {
            let v = images_de(&d, 30_000);
            pr.0.store(0, Relaxed);
            pr.1.store(v.len(), Relaxed);
            let fils = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
            std::thread::scope(|s| {
                for k in 0..fils {
                    let (v, t, pr, fin) = (&v, &t, &pr, &fin);
                    s.spawn(move || {
                        for p in v.iter().skip(k).step_by(fils) {
                            if !fin.load(Relaxed) {
                                return;
                            }
                            pr.0.fetch_add(1, Relaxed);
                            let Ok(img) = image::open(p) else { continue };
                            let petit = img.thumbnail(512, 512);
                            let n = nettete(&petit.to_luma8());
                            let capture = est_capture(p, a_exif(p));
                            let vignette = petit.thumbnail(110, 110).to_rgba8();
                            let taille = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                            t.lock().unwrap().push(Trouvee { chemin: p.clone(), nettete: n, capture, taille, vignette, coche: false });
                        }
                    });
                }
            });
            fin.store(false, Relaxed);
        });
    }

    fn ui_tri(&mut self, ui: &mut egui::Ui) {
        ui.label("Retrouve les photos ratées (floues) et les vieilles captures d'écran, pour faire de la place. Rien n'est supprimé sans ton accord : tout part à la corbeille.");
        let en_cours = self.tri_en_cours.load(Relaxed);
        ui.horizontal(|ui| {
            if ui.add_enabled(!en_cours, egui::Button::new("📂 Choisir un dossier de photos")).clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    self.vignettes.clear();
                    self.analyser(d);
                }
            }
            if en_cours {
                if ui.button("⏹ Arrêter").clicked() {
                    self.tri_en_cours.store(false, Relaxed);
                }
                ui.spinner();
                ui.label(format!("{}/{}", self.progression.0.load(Relaxed), self.progression.1.load(Relaxed)));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
        });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.voir_captures, false, "🌫 Photos floues");
            ui.selectable_value(&mut self.voir_captures, true, "🖼 Captures d'écran");
            if !self.voir_captures {
                crate::outil::curseur(ui, egui::Slider::new(&mut self.r.seuil, 5.0..=200.0).logarithmic(true).text("seuil de flou"));
            }
        });
        let mut t = self.trouvees.lock().unwrap();
        let seuil = self.r.seuil;
        let captures = self.voir_captures;
        let mut idx: Vec<usize> = (0..t.len()).filter(|i| if captures { t[*i].capture } else { !t[*i].capture && t[*i].nettete < seuil }).collect();
        idx.sort_by(|a, b| t[*a].nettete.total_cmp(&t[*b].nettete));
        let cochees: Vec<usize> = idx.iter().copied().filter(|i| t[*i].coche).collect();
        let total: u64 = cochees.iter().map(|i| t[*i].taille).sum();
        ui.horizontal(|ui| {
            ui.label(format!("{} photo(s) trouvée(s)", idx.len()));
            if ui.small_button("Tout cocher").clicked() {
                for i in &idx {
                    t[*i].coche = true;
                }
            }
            if ui.small_button("Tout décocher").clicked() {
                for i in &idx {
                    t[*i].coche = false;
                }
            }
            if ui.add_enabled(!cochees.is_empty(), egui::Button::new(format!("🗑 Mettre {} photo(s) à la corbeille ({})", cochees.len(), crate::disque::taille_lisible(total)))).clicked() {
                let mut n = 0;
                for i in &cochees {
                    if crate::disque::corbeille(&t[*i].chemin) {
                        n += 1;
                    }
                }
                let enlever: Vec<PathBuf> = cochees.iter().map(|i| t[*i].chemin.clone()).collect();
                t.retain(|x| !enlever.contains(&x.chemin));
                self.message = format!("✅ {n} photo(s) mises à la corbeille.");
                return;
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if !captures {
            ui.weak("Les plus floues sont en premier. Le chiffre sous chaque photo mesure la netteté : baisse le seuil si des photos nettes apparaissent.");
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for i in idx.iter().take(400) {
                    let x = &mut t[*i];
                    let tex = self.vignettes.entry(x.chemin.clone()).or_insert_with(|| texture(ui.ctx(), "vignette", &x.vignette)).id();
                    ui.vertical(|ui| {
                        ui.set_width(116.0);
                        let r = ui.add(egui::Image::new(egui::load::SizedTexture::new(tex, Vec2::new(110.0, 110.0 * x.vignette.height() as f32 / x.vignette.width().max(1) as f32))).sense(Sense::click()));
                        if r.clicked() {
                            x.coche = !x.coche;
                        }
                        if r.double_clicked() {
                            crate::outil::ouvrir(&x.chemin);
                        }
                        r.on_hover_text(format!("{}\nClic : cocher · double-clic : ouvrir", x.chemin.display()));
                        ui.checkbox(&mut x.coche, if captures { crate::disque::taille_lisible(x.taille) } else { format!("{:.0}", x.nettete) });
                    });
                }
            });
        });
    }

    fn ui_retouche(&mut self, ui: &mut egui::Ui) {
        ui.label("Éclaircis une photo trop sombre, enlève les yeux rouges et ajoute ton nom en filigrane.");
        let avant = self.r.clone();
        ui.horizontal_wrapped(|ui| {
            if ui.button("📂 Ouvrir une photo").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Images", &EXT).pick_file() {
                    match image::open(&p) {
                        Ok(i) => {
                            self.source = Some((p, i.to_rgba8()));
                            self.yeux.clear();
                            self.apercu = None;
                        }
                        Err(e) => self.message = format!("✖ {e}"),
                    }
                }
            }
            if self.source.is_some() {
                if ui.button("💾 Enregistrer").clicked() {
                    let r = self.r.retouche.clone();
                    let yeux = self.yeux.clone();
                    let f = self.police();
                    if let Some((p, img)) = &self.source {
                        let mut i = img.clone();
                        retoucher(&mut i, &r, &yeux, f.as_deref());
                        let sortie = a_cote(p, "retouche");
                        self.message = match sauver_jpeg(&i, &sortie) {
                            Ok(_) => format!("✅ Enregistrée : {}", sortie.display()),
                            Err(e) => format!("✖ {e}"),
                        };
                    }
                }
                if ui.button("↺ Tout remettre").clicked() {
                    self.r.retouche = Retouche::default();
                    self.yeux.clear();
                }
            }
        });
        let rt = &mut self.r.retouche;
        egui::CollapsingHeader::new("☀ Lumière").default_open(true).show(ui, |ui| {
            ui.checkbox(&mut rt.auto, "Réglage automatique");
            crate::outil::curseur(ui, egui::Slider::new(&mut rt.ombres, -0.5..=2.0).text("éclaircir les zones sombres"));
            crate::outil::curseur(ui, egui::Slider::new(&mut rt.contraste, -0.5..=1.0).text("contraste"));
            crate::outil::curseur(ui, egui::Slider::new(&mut rt.couleurs, -1.0..=1.0).text("couleurs"));
        });
        egui::CollapsingHeader::new("👁 Yeux rouges").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.toggle_value(&mut self.mode_yeux, "🎯 Cliquer sur les yeux");
                if !self.yeux.is_empty() && ui.button("↺ Annuler les yeux").clicked() {
                    self.yeux.clear();
                }
            });
            ui.weak("Active le mode, puis clique au centre de chaque œil rouge sur la photo.");
        });
        egui::CollapsingHeader::new("©  Filigrane").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Texte :");
                ui.add(egui::TextEdit::singleline(&mut rt.filigrane).hint_text("© Mon nom 2026"));
            });
            ui.horizontal_wrapped(|ui| {
                for (i, p) in POSITIONS.iter().enumerate() {
                    ui.selectable_value(&mut rt.position, i, *p);
                }
            });
            crate::outil::curseur(ui, egui::Slider::new(&mut rt.taille, 1.0..=15.0).text("taille"));
            crate::outil::curseur(ui, egui::Slider::new(&mut rt.opacite, 0.1..=1.0).text("opacité"));
            ui.checkbox(&mut rt.noir, "Texte noir (pour les photos claires)");
        });
        let rt = rt.clone();
        if ui.add_enabled(!rt.filigrane.trim().is_empty(), egui::Button::new("📚 Mettre ces réglages sur plusieurs photos…")).clicked() {
            if let Some(v) = rfd::FileDialog::new().add_filter("Images", &EXT).pick_files() {
                let f = self.police();
                let mut n = 0;
                for p in &v {
                    if let Ok(i) = image::open(p) {
                        let mut i = i.to_rgba8();
                        retoucher(&mut i, &rt, &[], f.as_deref());
                        if sauver_jpeg(&i, &a_cote(p, "filigrane")).is_ok() {
                            n += 1;
                        }
                    }
                }
                self.message = format!("✅ {n} photo(s) enregistrée(s) avec « _filigrane » à la fin du nom.");
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if self.r != avant {
            enregistrer("atelier_photo", &self.r);
        }
        let Some((_, src)) = &self.source else { return };
        let cle = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            serde_json::to_string(&self.r.retouche).unwrap_or_default().hash(&mut h);
            format!("{:?}", self.yeux).hash(&mut h);
            h.finish()
        };
        if self.apercu.as_ref().is_none_or(|a| a.0 != cle) {
            let mut petit = contenir(src, 1000, 800);
            let r = self.r.retouche.clone();
            let yeux = self.yeux.clone();
            let f = self.police();
            retoucher(&mut petit, &r, &yeux, f.as_deref());
            self.apercu = Some((cle, texture(ui.ctx(), "retouche", &petit)));
        }
        if let Some((_, t)) = &self.apercu {
            let s = t.size_vec2();
            let l = ui.available_width().min(s.x.max(1.0) * 2.0);
            let h = (l * s.y / s.x).min(ui.available_height().max(200.0));
            let taille = Vec2::new(h * s.x / s.y, h);
            let r = ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), taille)).sense(Sense::click()));
            if self.mode_yeux && r.clicked() {
                if let Some(p) = r.interact_pointer_pos() {
                    let (x, y) = ((p.x - r.rect.left()) / r.rect.width(), (p.y - r.rect.top()) / r.rect.height());
                    self.yeux.push((x, y, 0.02));
                }
            }
        }
    }

    fn ui_fonds(&mut self, ui: &mut egui::Ui) {
        ui.label("Fais un fond d'écran avec tes photos préférées, à la taille exacte de ton écran.");
        let (l, h) = taille_ecran();
        let mut changer = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("🖼 Choisir des photos").clicked() {
                if let Some(v) = rfd::FileDialog::new().add_filter("Images", &EXT).pick_files() {
                    self.photos_fond = v;
                    changer = true;
                }
            }
            ui.label(format!("{} photo(s) · écran {l} × {h}", self.photos_fond.len()));
        });
        ui.horizontal(|ui| {
            for (i, n) in ["🖼 Une seule photo", "▦ Mosaïque", "📸 Polaroïds sur fond flou"].iter().enumerate() {
                changer |= ui.selectable_value(&mut self.mode_fond, i, *n).changed();
            }
            if ui.button("🎲 Mélanger").clicked() && self.photos_fond.len() > 1 {
                let n = self.photos_fond.len();
                for i in (1..n).rev() {
                    self.photos_fond.swap(i, crate::outil::hasard(i as u64 + 1) as usize);
                }
                changer = true;
            }
        });
        if changer && !self.photos_fond.is_empty() {
            let imgs: Vec<RgbaImage> = self.photos_fond.iter().take(12).filter_map(|p| image::open(p).ok().map(|i| i.thumbnail(1600, 1600).to_rgba8())).collect();
            let f = fond(&imgs, self.mode_fond, l, h);
            let petit = image::imageops::resize(&f, 800, 800 * h / l, image::imageops::FilterType::Triangle);
            self.fond_fait = Some((f, texture(ui.ctx(), "fond", &petit)));
        }
        if let Some((img, t)) = &self.fond_fait {
            if ui.button(RichText::new("✅ Mettre en fond d'écran").strong()).clicked() {
                let d = base().join("fonds_photos");
                let _ = std::fs::create_dir_all(&d);
                let p = d.join(format!("fond_{}.jpg", crate::pressepapiers::maintenant_utc()));
                self.message = match sauver_jpeg(img, &p) {
                    Ok(_) => {
                        crate::systeme::fond_bureau(&p);
                        "✅ Fond d'écran changé.".into()
                    }
                    Err(e) => format!("✖ {e}"),
                };
            }
            if !self.message.is_empty() {
                ui.label(&self.message);
            }
            let lg = ui.available_width().min(800.0);
            ui.image(egui::load::SizedTexture::new(t.id(), Vec2::new(lg, lg * h as f32 / l as f32)));
        }
    }

    fn ui_film(&mut self, ui: &mut egui::Ui) {
        ui.label("Un petit film avec les photos d'une année, dans l'ordre, avec la date et ta musique. Idéal pour le réveillon !");
        let avant = self.r.clone();
        ui.horizontal(|ui| {
            if ui.button("📂 Dossier de photos").clicked() {
                self.dossier_film = rfd::FileDialog::new().pick_folder();
            }
            ui.label(self.dossier_film.as_ref().map(|d| d.display().to_string()).unwrap_or("aucun".into()));
        });
        ui.horizontal(|ui| {
            ui.label("Année :");
            ui.add(egui::DragValue::new(&mut self.annee).range(1990..=2100));
            crate::outil::curseur(ui, egui::Slider::new(&mut self.r.secondes, 1.5..=6.0).text("secondes par photo"));
        });
        ui.horizontal(|ui| {
            if ui.button("🎵 Musique (facultatif)").clicked() {
                self.musique = rfd::FileDialog::new().add_filter("Musique", &["mp3", "m4a", "ogg", "flac", "wav"]).pick_file();
            }
            if let Some(m) = &self.musique {
                ui.label(m.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                if ui.small_button("✖").clicked() {
                    self.musique = None;
                }
            }
        });
        let en_cours = self.film_en_cours.load(Relaxed);
        if ui.add_enabled(!en_cours && self.dossier_film.is_some(), egui::Button::new(RichText::new("🎬 Créer le film").strong())).clicked() {
            self.film_en_cours.store(true, Relaxed);
            *self.film_fait.lock().unwrap() = None;
            let (d, a, s, m, f) = (self.dossier_film.clone().unwrap(), self.annee, self.r.secondes, self.musique.clone(), self.police());
            let (msg, fin, fait) = (self.film_msg.clone(), self.film_en_cours.clone(), self.film_fait.clone());
            std::thread::spawn(move || {
                match film(d, a, s, m, f, msg.clone()) {
                    Ok(p) => {
                        *msg.lock().unwrap() = format!("✅ Film prêt : {}", p.display());
                        *fait.lock().unwrap() = Some(p);
                    }
                    Err(e) => *msg.lock().unwrap() = format!("✖ {e}"),
                }
                fin.store(false, Relaxed);
            });
        }
        ui.horizontal(|ui| {
            if en_cours {
                ui.spinner();
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
            }
            ui.label(self.film_msg.lock().unwrap().clone());
        });
        if let Some(p) = self.film_fait.lock().unwrap().clone() {
            if ui.button("▶ Regarder").clicked() {
                crate::outil::ouvrir(&p);
            }
        }
        ui.weak("Au plus 150 photos, choisies régulièrement dans l'année. La date vient de l'appareil photo (sinon de la date du fichier).");
        if self.r != avant {
            enregistrer("atelier_photo", &self.r);
        }
    }
}

impl Outil for AtelierPhoto {
    fn nom(&self) -> &'static str {
        "🖼 Atelier photo"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Atelier photo");
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["🌫 Photos ratées", "☀ Retoucher", "🖥 Fond d'écran", "🎬 Film de l'année"].iter().enumerate() {
                if ui.selectable_value(&mut self.onglet, k, *n).clicked() {
                    self.message.clear();
                }
            }
        });
        ui.separator();
        match self.onglet {
            0 => self.ui_tri(ui),
            1 => self.ui_retouche(ui),
            2 => self.ui_fonds(ui),
            _ => self.ui_film(ui),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flou_et_retouches() {
        let net = GrayImage::from_fn(64, 64, |x, y| image::Luma([if (x / 4 + y / 4) % 2 == 0 { 0 } else { 255 }]));
        let flou = image::imageops::blur(&net, 6.0);
        assert!(nettete(&net) > 10.0 * nettete(&flou));
        assert!(est_capture(Path::new("Capture d'écran 2026.png"), false));
        assert!(!est_capture(Path::new("IMG_0001.jpg"), true));
        let mut img = RgbaImage::from_pixel(50, 50, Rgba([200, 40, 40, 255]));
        retoucher(&mut img, &Retouche::default(), &[(0.5, 0.5, 0.2)], None);
        assert_eq!(img.get_pixel(25, 25)[0], 40);
        assert_eq!(img.get_pixel(0, 0)[0], 200);
        assert_eq!(fond(&[img.clone()], 1, 320, 180).dimensions(), (320, 180));
        assert_eq!(fond(&[img], 2, 320, 180).dimensions(), (320, 180));
    }
}
