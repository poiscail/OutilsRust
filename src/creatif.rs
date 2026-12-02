//! Créatif : mini-éditeur d'images (139), créateur de GIF (140), mèmes (141), palettes de couleurs (142),
//! icônes .ico (143), icônes et couleurs de dossiers (144).
use crate::outil::{Cat, Outil};
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense};
use image::{imageops, DynamicImage, Rgba, RgbaImage};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use crate::editeur_image::{afficher, enregistrer_sous, ouvrir_image, texture};

/// Police Windows (première trouvée).
pub(crate) fn police(noms: &[&str]) -> Option<FontVec> {
    let d = PathBuf::from(std::env::var("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts");
    noms.iter().find_map(|n| FontVec::try_from_vec(std::fs::read(d.join(n)).ok()?).ok())
}

/// Largeur en pixels d'un texte.
pub(crate) fn largeur(f: &FontVec, taille: f32, t: &str) -> f32 {
    let s = f.as_scaled(PxScale::from(taille));
    t.chars().map(|c| s.h_advance(f.glyph_id(c))).sum()
}

/// Écrit `t` à (x, y) (haut-gauche), avec un contour optionnel.
pub fn ecrire(img: &mut RgbaImage, f: &FontVec, taille: f32, x: f32, y: f32, t: &str, couleur: [u8; 3], contour: Option<([u8; 3], i32)>) {
    let s = f.as_scaled(PxScale::from(taille));
    let mut passes: Vec<(i32, i32, [u8; 3])> = vec![];
    if let Some((c, e)) = contour {
        for dy in -e..=e {
            for dx in -e..=e {
                if dx * dx + dy * dy <= e * e && (dx, dy) != (0, 0) {
                    passes.push((dx, dy, c));
                }
            }
        }
    }
    passes.push((0, 0, couleur));
    for (dx, dy, c) in passes {
        let mut cx = x;
        for ch in t.chars() {
            let id = f.glyph_id(ch);
            let g = id.with_scale_and_position(PxScale::from(taille), ab_glyph::point(cx + dx as f32, y + s.ascent() + dy as f32));
            if let Some(o) = f.outline_glyph(g) {
                let b = o.px_bounds();
                o.draw(|gx, gy, cov| {
                    let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                    if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() && cov > 0.0 {
                        let p = img.get_pixel_mut(px as u32, py as u32);
                        for k in 0..3 {
                            p[k] = (p[k] as f32 * (1.0 - cov) + c[k] as f32 * cov) as u8;
                        }
                        p[3] = p[3].max((cov * 255.0) as u8);
                    }
                });
            }
            cx += s.h_advance(id);
        }
    }
}

/// Coupe un texte en lignes qui tiennent dans `max` pixels.
pub fn couper(f: &FontVec, taille: f32, t: &str, max: f32) -> Vec<String> {
    let mut lignes = vec![];
    let mut l = String::new();
    for mot in t.split_whitespace() {
        let essai = if l.is_empty() { mot.to_string() } else { format!("{l} {mot}") };
        if largeur(f, taille, &essai) > max && !l.is_empty() {
            lignes.push(std::mem::take(&mut l));
            l = mot.to_string();
        } else {
            l = essai;
        }
    }
    if !l.is_empty() {
        lignes.push(l);
    }
    lignes
}

// ---------------------------------------------------------------------------------------------------
// 141 · Mèmes
// ---------------------------------------------------------------------------------------------------

pub fn meme(base: &RgbaImage, f: &FontVec, haut: &str, bas: &str) -> RgbaImage {
    let mut img = base.clone();
    let (l, h) = (img.width() as f32, img.height() as f32);
    let taille = (h / 9.0).max(18.0);
    let marge = l * 0.04;
    for (texte, en_haut) in [(haut, true), (bas, false)] {
        let t = texte.trim().to_uppercase();
        if t.is_empty() {
            continue;
        }
        let lignes = couper(f, taille, &t, l - 2.0 * marge);
        let hl = taille * 1.05;
        let y0 = if en_haut { h * 0.03 } else { h - h * 0.03 - hl * lignes.len() as f32 };
        for (i, li) in lignes.iter().enumerate() {
            let x = (l - largeur(f, taille, li)) / 2.0;
            ecrire(&mut img, f, taille, x, y0 + i as f32 * hl, li, [255, 255, 255], Some(([0, 0, 0], (taille / 16.0).ceil() as i32)));
        }
    }
    img
}

pub struct Memes {
    base: Option<RgbaImage>,
    haut: String,
    bas: String,
    police: Option<FontVec>,
    tex: Option<(String, egui::TextureHandle)>,
    message: String,
}

impl Memes {
    pub fn new() -> Self {
        Memes { base: None, haut: "Quand le code compile".into(), bas: "du premier coup".into(), police: None, tex: None, message: String::new() }
    }
}

impl Outil for Memes {
    fn nom(&self) -> &'static str {
        "😂 Créateur de mèmes"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Créateur de mèmes");
        if let Some(p) = ui.ctx().input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.base = image::open(p).ok().map(|i| i.to_rgba8());
            self.tex = None;
        }
        if self.police.is_none() {
            self.police = police(&["impact.ttf", "arialbd.ttf", "arial.ttf"]);
        }
        ui.horizontal(|ui| {
            if ui.button("📂 Image…").clicked() {
                self.base = ouvrir_image().map(|x| x.1);
                self.tex = None;
            }
            ui.add(egui::TextEdit::singleline(&mut self.haut).hint_text("texte du haut").desired_width(220.0));
            ui.add(egui::TextEdit::singleline(&mut self.bas).hint_text("texte du bas").desired_width(220.0));
        });
        let (Some(b), Some(f)) = (&self.base, &self.police) else {
            ui.weak("Choisis une image (ou glisse-la ici).");
            return;
        };
        let cle = format!("{}|{}", self.haut, self.bas);
        let img = meme(b, f, &self.haut, &self.bas);
        if self.tex.as_ref().is_none_or(|t| t.0 != cle) {
            self.tex = Some((cle, texture(ui.ctx(), &img, "meme")));
        }
        ui.horizontal(|ui| {
            if ui.button("💾 Enregistrer…").clicked() {
                if let Some(m) = enregistrer_sous(&img, "meme.png") {
                    self.message = m;
                }
            }
            if ui.button("📋 Copier (à coller dans Discord)").clicked() {
                crate::pressepapiers::win::ecrire_dib(&crate::pressepapiers::rgba_dib(img.width(), img.height(), img.as_raw()));
                self.message = "Copié.".into();
            }
            ui.label(&self.message);
        });
        if let Some((_, t)) = &self.tex {
            afficher(ui, t, img.width(), img.height());
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 142 · Palettes
// ---------------------------------------------------------------------------------------------------

/// Couleurs dominantes (k-moyennes sur une version réduite), de la plus présente à la moins présente.
pub fn palette(img: &RgbaImage, k: usize) -> Vec<([u8; 3], f32)> {
    let petite = imageops::resize(img, 96, 96, imageops::FilterType::Triangle);
    let px: Vec<[f32; 3]> = petite.pixels().filter(|p| p[3] > 128).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
    if px.is_empty() {
        return vec![];
    }
    let k = k.min(px.len());
    // centres de départ répartis dans la liste triée par luminosité : résultat stable
    let mut tri = px.clone();
    tri.sort_by(|a, b| (a[0] + a[1] + a[2]).total_cmp(&(b[0] + b[1] + b[2])));
    let mut c: Vec<[f32; 3]> = (0..k).map(|i| tri[(i * 2 + 1) * tri.len() / (2 * k)]).collect();
    let mut groupe = vec![0usize; px.len()];
    for _ in 0..12 {
        for (i, p) in px.iter().enumerate() {
            groupe[i] = (0..k).min_by(|&a, &b| {
                let d = |c: &[f32; 3]| (0..3).map(|j| (p[j] - c[j]).powi(2)).sum::<f32>();
                d(&c[a]).total_cmp(&d(&c[b]))
            }).unwrap();
        }
        for (j, cj) in c.iter_mut().enumerate() {
            let membres: Vec<&[f32; 3]> = px.iter().zip(&groupe).filter(|(_, g)| **g == j).map(|(p, _)| p).collect();
            if !membres.is_empty() {
                for x in 0..3 {
                    cj[x] = membres.iter().map(|p| p[x]).sum::<f32>() / membres.len() as f32;
                }
            }
        }
    }
    let mut r: Vec<([u8; 3], f32)> = c.iter().enumerate().map(|(j, cj)| {
        ([cj[0] as u8, cj[1] as u8, cj[2] as u8], groupe.iter().filter(|g| **g == j).count() as f32 / px.len() as f32)
    }).filter(|x| x.1 > 0.0).collect();
    r.sort_by(|a, b| b.1.total_cmp(&a.1));
    r
}

pub struct Palettes {
    img: Option<(RgbaImage, egui::TextureHandle)>,
    n: usize,
    couleurs: Vec<([u8; 3], f32)>,
}

impl Palettes {
    pub fn new() -> Self {
        Palettes { img: None, n: 6, couleurs: vec![] }
    }
}

impl Outil for Palettes {
    fn nom(&self) -> &'static str {
        "🎨 Palette d'une image"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Palette de couleurs d'une image");
        let depose = ui.ctx().input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())).and_then(|p| image::open(p).ok()).map(|i| i.to_rgba8());
        let mut nouvelle = depose;
        ui.horizontal(|ui| {
            if ui.button("📂 Image…").clicked() {
                nouvelle = ouvrir_image().map(|x| x.1);
            }
            if ui.add(egui::Slider::new(&mut self.n, 3..=12).text("couleurs")).changed() {
                if let Some((i, _)) = &self.img {
                    self.couleurs = palette(i, self.n);
                }
            }
        });
        if let Some(i) = nouvelle {
            self.couleurs = palette(&i, self.n);
            let t = texture(ui.ctx(), &i, "palette");
            self.img = Some((i, t));
        }
        if !self.couleurs.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (c, part) in &self.couleurs {
                    let hex = crate::capture::hex(*c);
                    ui.vertical(|ui| {
                        let (r, rep) = ui.allocate_exact_size(egui::vec2(90.0, 70.0), Sense::click());
                        ui.painter().rect_filled(r, 8.0, Color32::from_rgb(c[0], c[1], c[2]));
                        if rep.on_hover_text("Clic : copier").clicked() {
                            ui.ctx().copy_text(hex.clone());
                        }
                        ui.label(RichText::new(&hex).monospace());
                        ui.weak(format!("{:.0} %", part * 100.0));
                    });
                }
            });
            if ui.button("📋 Copier toute la palette").clicked() {
                ui.ctx().copy_text(self.couleurs.iter().map(|(c, _)| crate::capture::hex(*c)).collect::<Vec<_>>().join(", "));
            }
        }
        if let Some((i, t)) = &self.img {
            afficher(ui, t, i.width(), i.height());
        } else {
            ui.weak("Choisis une image (ou glisse-la ici) : ses couleurs principales s'affichent, clic pour copier le code.");
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 143 · Icônes .ico / 144 · Dossiers personnalisés
// ---------------------------------------------------------------------------------------------------

/// Fichier .ico avec plusieurs tailles (chaque image enregistrée en PNG, comme le fait Windows).
pub fn ico(img: &RgbaImage, tailles: &[u32]) -> Vec<u8> {
    let carre = {
        let c = img.width().max(img.height());
        let mut fond = RgbaImage::from_pixel(c, c, Rgba([0, 0, 0, 0]));
        imageops::overlay(&mut fond, img, ((c - img.width()) / 2) as i64, ((c - img.height()) / 2) as i64);
        fond
    };
    let images: Vec<Vec<u8>> = tailles.iter().map(|&t| {
        let r = imageops::resize(&carre, t, t, imageops::FilterType::Lanczos3);
        let mut b = std::io::Cursor::new(vec![]);
        let _ = r.write_to(&mut b, image::ImageFormat::Png);
        b.into_inner()
    }).collect();
    let mut out = vec![0, 0, 1, 0];
    out.extend((tailles.len() as u16).to_le_bytes());
    let mut decalage = 6 + 16 * tailles.len() as u32;
    for (t, d) in tailles.iter().zip(&images) {
        let c = if *t >= 256 { 0 } else { *t as u8 };
        out.extend([c, c, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((d.len() as u32).to_le_bytes());
        out.extend(decalage.to_le_bytes());
        decalage += d.len() as u32;
    }
    for d in images {
        out.extend(d);
    }
    out
}

/// Icône de dossier dessinée dans une couleur (256 × 256).
pub fn dossier_colore(c: [u8; 3]) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(256, 256, Rgba([0, 0, 0, 0]));
    let fonce = [(c[0] as f32 * 0.75) as u8, (c[1] as f32 * 0.75) as u8, (c[2] as f32 * 0.75) as u8];
    let arrondi = |x: i32, y: i32, x0: i32, y0: i32, x1: i32, y1: i32, r: i32| -> bool {
        if x < x0 || x > x1 || y < y0 || y > y1 {
            return false;
        }
        let cx = x.clamp(x0 + r, x1 - r);
        let cy = y.clamp(y0 + r, y1 - r);
        (x - cx).pow(2) + (y - cy).pow(2) <= r * r
    };
    for y in 0..256 {
        for x in 0..256 {
            let (xi, yi) = (x as i32, y as i32);
            let p = if arrondi(xi, yi, 20, 70, 236, 220, 18) {
                Some(c)
            } else if arrondi(xi, yi, 20, 44, 120, 100, 14) || arrondi(xi, yi, 20, 56, 236, 110, 16) {
                Some(fonce)
            } else {
                None
            };
            if let Some(p) = p {
                img.put_pixel(x, y, Rgba([p[0], p[1], p[2], 255]));
            }
        }
    }
    img
}

pub fn appliquer_icone_dossier(dossier: &Path, icone: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let ini = dossier.join("desktop.ini");
    let _ = std::process::Command::new("attrib").args(["-s", "-h"]).arg(&ini).creation_flags(0x0800_0000).status();
    let contenu = format!("[.ShellClassInfo]\r\nIconResource={},0\r\n[ViewState]\r\nMode=\r\nVid=\r\nFolderType=Generic\r\n", icone.display());
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain(contenu.encode_utf16().flat_map(|u| u.to_le_bytes())).collect();
    std::fs::write(&ini, utf16).map_err(|e| e.to_string())?;
    let _ = std::process::Command::new("attrib").args(["+s", "+h"]).arg(&ini).creation_flags(0x0800_0000).status();
    let _ = std::process::Command::new("attrib").arg("+r").arg(dossier).creation_flags(0x0800_0000).status();
    unsafe { windows_sys::Win32::UI::Shell::SHChangeNotify(0x0800_0000 /* SHCNE_ASSOCCHANGED */, 0, std::ptr::null(), std::ptr::null()) };
    Ok(())
}

pub struct Icones {
    img: Option<(RgbaImage, egui::TextureHandle)>,
    dossier: Option<PathBuf>,
    couleur: [u8; 3],
    message: String,
}

impl Icones {
    pub fn new() -> Self {
        Icones { img: None, dossier: None, couleur: [255, 95, 162], message: String::new() }
    }
}

impl Outil for Icones {
    fn nom(&self) -> &'static str {
        "🗂 Icônes et dossiers"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Icônes et dossiers personnalisés");
        ui.strong("1. Créer une icône (.ico)");
        ui.horizontal(|ui| {
            if ui.button("📂 À partir d'une image…").clicked() {
                if let Some((_, i)) = ouvrir_image() {
                    let t = texture(ui.ctx(), &i, "ico");
                    self.img = Some((i, t));
                }
            }
            ui.label("ou un dossier coloré :");
            ui.color_edit_button_srgb(&mut self.couleur);
            for c in [[255, 95, 162], [170, 120, 255], [90, 170, 255], [80, 200, 140], [255, 200, 60], [255, 110, 80], [120, 120, 130]] {
                let (r, rep) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
                ui.painter().circle_filled(r.center(), 8.0, Color32::from_rgb(c[0], c[1], c[2]));
                if rep.clicked() {
                    self.couleur = c;
                }
            }
            if ui.button("🎨 Dossier de cette couleur").clicked() {
                let i = dossier_colore(self.couleur);
                let t = texture(ui.ctx(), &i, "ico");
                self.img = Some((i, t));
            }
        });
        let Some((img, t)) = &self.img else { return };
        ui.add(egui::Image::new(t).fit_to_exact_size(egui::vec2(128.0, 128.0)));
        let donnees = ico(img, &[16, 24, 32, 48, 64, 128, 256]);
        ui.horizontal(|ui| {
            if ui.button("💾 Enregistrer le .ico…").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Icône", &["ico"]).set_file_name("icone.ico").save_file() {
                    self.message = std::fs::write(&p, &donnees).map(|_| format!("✔ {}", p.display())).unwrap_or_else(|e| e.to_string());
                }
            }
        });
        ui.separator();
        ui.strong("2. La mettre sur un dossier");
        ui.horizontal(|ui| {
            if ui.button("📁 Choisir le dossier…").clicked() {
                self.dossier = rfd::FileDialog::new().pick_folder();
            }
            if let Some(d) = &self.dossier {
                ui.monospace(d.display().to_string());
                if ui.button("Appliquer l'icône").clicked() {
                    // l'icône est rangée dans le dossier d'Outils pour ne pas encombrer le dossier
                    let rep = crate::outil::base().join("icones");
                    let _ = std::fs::create_dir_all(&rep);
                    let f = rep.join(format!("dossier_{:x}.ico", crate::outil::hasard(u64::MAX)));
                    self.message = std::fs::write(&f, &donnees).map_err(|e| e.to_string()).and_then(|_| appliquer_icone_dossier(d, &f))
                        .map(|_| "✔ Icône appliquée (l'explorateur peut mettre quelques secondes à la montrer).".to_string()).unwrap_or_else(|e| e);
                }
                if ui.button("Remettre l'icône normale").clicked() {
                    use std::os::windows::process::CommandExt;
                    let ini = d.join("desktop.ini");
                    let _ = std::process::Command::new("attrib").args(["-s", "-h"]).arg(&ini).creation_flags(0x0800_0000).status();
                    let _ = std::fs::remove_file(ini);
                    self.message = "Icône d'origine remise.".into();
                }
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 140 · Créateur de GIF (depuis une vidéo)
// ---------------------------------------------------------------------------------------------------

pub struct CreateurGif {
    video: Option<PathBuf>,
    debut: String,
    duree: f32,
    fps: u32,
    largeur: u32,
    etat: Arc<Mutex<(bool, String)>>,
}

impl CreateurGif {
    pub fn new() -> Self {
        CreateurGif { video: None, debut: "0:00".into(), duree: 4.0, fps: 15, largeur: 480, etat: Arc::new(Mutex::new((false, String::new()))) }
    }
}

impl Outil for CreateurGif {
    fn nom(&self) -> &'static str {
        "🎞 Créateur de GIF"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Créateur de GIF");
        if let Some(p) = ui.ctx().input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.video = Some(p);
        }
        ui.horizontal(|ui| {
            if ui.button("📂 Vidéo…").clicked() {
                self.video = rfd::FileDialog::new().pick_file();
            }
            if let Some(v) = &self.video {
                ui.label(v.file_name().unwrap_or_default().to_string_lossy());
            } else {
                ui.weak("ou glisse une vidéo, un clip, un replay…");
            }
        });
        let Some(v) = self.video.clone() else { return };
        egui::Grid::new("gif").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Début");
            ui.add(egui::TextEdit::singleline(&mut self.debut).desired_width(70.0));
            ui.end_row();
            ui.label("Durée");
            ui.add(egui::Slider::new(&mut self.duree, 0.5..=20.0).suffix(" s"));
            ui.end_row();
            ui.label("Images par seconde");
            ui.add(egui::Slider::new(&mut self.fps, 5..=30));
            ui.end_row();
            ui.label("Largeur");
            ui.horizontal(|ui| {
                for l in [320, 480, 640, 800] {
                    ui.selectable_value(&mut self.largeur, l, format!("{l} px"));
                }
            });
            ui.end_row();
        });
        let (occupe, m) = self.etat.lock().unwrap().clone();
        if ui.add_enabled(!occupe, egui::Button::new(RichText::new("🎞 Créer le GIF").size(16.0))).clicked() {
            let debut = crate::video::lire_temps(&self.debut).unwrap_or(0.0);
            let (d, f, l, e) = (self.duree, self.fps, self.largeur, self.etat.clone());
            *e.lock().unwrap() = (true, "Création…".into());
            std::thread::spawn(move || {
                
                let dest = v.with_file_name(format!("{}.gif", v.file_stem().unwrap_or_default().to_string_lossy()));
                let filtre = format!("fps={f},scale={l}:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4");
                let o = crate::dependances::commande("ffmpeg").map_err(std::io::Error::other).and_then(|mut c| c.args(["-y", "-v", "error", "-ss", &debut.to_string(), "-t", &d.to_string(), "-i"]).arg(&v)
                    .args(["-vf", &filtre, "-loop", "0"]).arg(&dest).output());
                *e.lock().unwrap() = (false, match o {
                    Ok(o) if o.status.success() => format!("✔ {} ({})", dest.display(), crate::disque::taille_lisible(dest.metadata().map(|m| m.len()).unwrap_or(0))),
                    Ok(o) => format!("✖ {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("échec")),
                    Err(e) => format!("✖ {e}"),
                });
            });
        }
        if occupe {
            ui.spinner();
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        }
        ui.label(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichier_ico() {
        let img = RgbaImage::from_pixel(40, 20, Rgba([255, 0, 0, 255]));
        let d = ico(&img, &[16, 256]);
        assert_eq!(&d[..6], &[0, 0, 1, 0, 2, 0]);
        assert_eq!(d[6], 16); // largeur de la 1re image
        assert_eq!(d[22], 0); // 256 s'écrit 0
        let off = u32::from_le_bytes(d[18..22].try_into().unwrap()) as usize;
        assert_eq!(&d[off..off + 4], b"\x89PNG");
    }

    #[test]
    fn couleurs() {
        let mut img = RgbaImage::from_pixel(100, 100, Rgba([250, 10, 10, 255]));
        for y in 0..100 {
            for x in 0..30 {
                img.put_pixel(x, y, Rgba([10, 10, 250, 255]));
            }
        }
        let p = palette(&img, 2);
        assert_eq!(p.len(), 2);
        assert!(p[0].0[0] > 200 && p[0].1 > 0.6); // rouge majoritaire
        assert!(p[1].0[2] > 200);
        assert_eq!(dossier_colore([255, 0, 0]).get_pixel(128, 150)[0], 255);
    }
}
