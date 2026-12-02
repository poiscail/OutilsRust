//! Éditeur d'images (PC, Linux, téléphone) : recadrer, pivoter, luminosité, netteté, texte, taille.
use crate::creatif::{ecrire, police};
use crate::outil::{Cat, Outil};
use ab_glyph::FontVec;
use eframe::egui::{self, Color32, Pos2, Rect, Sense};
use image::{imageops, DynamicImage, RgbaImage};
use std::path::PathBuf;

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif", "tif", "tiff"];

pub(crate) fn texture(ctx: &egui::Context, img: &RgbaImage, nom: &str) -> egui::TextureHandle {
    ctx.load_texture(nom, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
}

pub(crate) fn ouvrir_image() -> Option<(PathBuf, RgbaImage)> {
    let p = rfd::FileDialog::new().add_filter("Images", IMAGES).pick_file()?;
    let i = image::open(&p).ok()?.to_rgba8();
    Some((p, i))
}

pub(crate) fn enregistrer_sous(img: &RgbaImage, nom: &str) -> Option<String> {
    let p = rfd::FileDialog::new().add_filter("PNG", &["png"]).add_filter("JPEG", &["jpg"]).set_file_name(nom).save_file()?;
    let r = if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg")) { DynamicImage::ImageRgba8(img.clone()).to_rgb8().save(&p) } else { img.save(&p) };
    Some(match r {
        Ok(()) => format!("✔ {}", p.display()),
        Err(e) => format!("✖ {e}"),
    })
}

/// Affiche l'image ajustée ; renvoie (zone, échelle, réponse) pour les interactions.
pub(crate) fn afficher(ui: &mut egui::Ui, t: &egui::TextureHandle, l: u32, h: u32) -> (Rect, f32, egui::Response) {
    let dispo = ui.available_size();
    let e = (dispo.x / l as f32).min((dispo.y - 10.0) / h as f32).min(1.0).max(0.05);
    let (zone, rep) = ui.allocate_exact_size(egui::vec2(l as f32 * e, h as f32 * e), Sense::drag());
    ui.painter().image(t.id(), zone, Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
    (zone, e, rep)
}

// ---------------------------------------------------------------------------------------------------
// 139 · Mini-éditeur d'images
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub struct Reglages {
    pub luminosite: i32,
    pub contraste: f32,
    pub saturation: f32,
    /// Netteté (0 = rien) : rattrape une photo un peu floue.
    pub nettete: f32,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages { luminosite: 0, contraste: 0.0, saturation: 1.0, nettete: 0.0 }
    }
}

pub fn appliquer_reglages(img: &RgbaImage, r: Reglages) -> RgbaImage {
    let mut d = DynamicImage::ImageRgba8(img.clone());
    if r.luminosite != 0 {
        d = d.brighten(r.luminosite);
    }
    if r.contraste != 0.0 {
        d = d.adjust_contrast(r.contraste);
    }
    if r.nettete > 0.05 {
        d = d.unsharpen(0.6 + r.nettete, 1);
    }
    let mut o = d.to_rgba8();
    if (r.saturation - 1.0).abs() > 0.01 {
        for p in o.pixels_mut() {
            let g = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
            for k in 0..3 {
                p[k] = (g + (p[k] as f32 - g) * r.saturation).clamp(0.0, 255.0) as u8;
            }
        }
    }
    o
}

pub struct Editeur {
    chemin: Option<PathBuf>,
    base: Option<RgbaImage>,
    r: Reglages,
    tex: Option<egui::TextureHandle>,
    sale: bool,
    recadre: Option<(Pos2, Pos2)>,
    mode_recadre: bool,
    texte: String,
    taille_texte: f32,
    couleur: [u8; 3],
    police: Option<FontVec>,
    largeur_cible: u32,
    message: String,
}

impl Editeur {
    pub fn new() -> Self {
        Editeur { chemin: None, base: None, r: Reglages::default(), tex: None, sale: true, recadre: None, mode_recadre: false, texte: String::new(), taille_texte: 48.0,
            couleur: [255, 255, 255], police: None, largeur_cible: 0, message: String::new() }
    }

    fn resultat(&self) -> Option<RgbaImage> {
        self.base.as_ref().map(|b| appliquer_reglages(b, self.r))
    }

    fn figer(&mut self) {
        if let Some(i) = self.resultat() {
            self.base = Some(i);
            self.r = Reglages::default();
            self.sale = true;
        }
    }
}

impl Outil for Editeur {
    fn nom(&self) -> &'static str {
        "🖌 Éditeur d'images"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Éditeur d'images");
        if let Some(p) = ui.ctx().input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            if let Ok(i) = image::open(&p) {
                self.base = Some(i.to_rgba8());
                self.chemin = Some(p);
                self.sale = true;
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("📂 Ouvrir…").clicked() {
                if let Some((p, i)) = ouvrir_image() {
                    self.base = Some(i);
                    self.chemin = Some(p);
                    self.r = Reglages::default();
                    self.sale = true;
                }
            }
            if self.base.is_some() {
                if ui.button("⟲").on_hover_text("Pivoter à gauche").clicked() {
                    self.figer();
                    self.base = self.base.take().map(|b| imageops::rotate270(&b));
                }
                if ui.button("⟳").on_hover_text("Pivoter à droite").clicked() {
                    self.figer();
                    self.base = self.base.take().map(|b| imageops::rotate90(&b));
                }
                if ui.button("⇋").on_hover_text("Miroir").clicked() {
                    self.figer();
                    self.base = self.base.take().map(|b| imageops::flip_horizontal(&b));
                }
                ui.toggle_value(&mut self.mode_recadre, "✂ Recadrer");
                if ui.button("💾 Enregistrer sous…").clicked() {
                    if let Some(i) = self.resultat() {
                        let n = self.chemin.as_ref().and_then(|p| p.file_stem()).map(|s| format!("{} (modifiée).png", s.to_string_lossy())).unwrap_or("image.png".into());
                        if let Some(m) = enregistrer_sous(&i, &n) {
                            self.message = m;
                        }
                    }
                }
                #[cfg(windows)]
                if ui.button("📋 Copier").clicked() {
                    if let Some(i) = self.resultat() {
                        crate::pressepapiers::win::ecrire_dib(&crate::pressepapiers::rgba_dib(i.width(), i.height(), i.as_raw()));
                        self.message = "Copiée.".into();
                    }
                }
            }
        });
        let Some(base) = self.base.clone() else {
            ui.weak("Ouvre une image ou glisse-la ici.");
            return;
        };
        let avant = self.r;
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::Slider::new(&mut self.r.luminosite, -100..=100).text("luminosité"));
            ui.add(egui::Slider::new(&mut self.r.contraste, -60.0..=60.0).text("contraste"));
            ui.add(egui::Slider::new(&mut self.r.nettete, 0.0..=3.0).text("netteté (photo floue)"));
            ui.add(egui::Slider::new(&mut self.r.saturation, 0.0..=2.0).text("couleurs"));
            if ui.small_button("Réinitialiser").clicked() {
                self.r = Reglages::default();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.texte).hint_text("texte à ajouter").desired_width(200.0));
            ui.add(egui::Slider::new(&mut self.taille_texte, 12.0..=200.0).text("taille"));
            ui.color_edit_button_srgb(&mut self.couleur);
            ui.weak("puis clique sur l'image pour le placer");
            ui.separator();
            ui.add(egui::DragValue::new(&mut self.largeur_cible).range(0..=10000).prefix("largeur ").suffix(" px"));
            if ui.add_enabled(self.largeur_cible > 0, egui::Button::new("Redimensionner")).clicked() {
                self.figer();
                let l = self.largeur_cible;
                self.base = self.base.take().map(|b| {
                    let h = (b.height() as f32 * l as f32 / b.width() as f32).round().max(1.0) as u32;
                    imageops::resize(&b, l, h, imageops::FilterType::Lanczos3)
                });
            }
            ui.weak(format!("{} × {}", base.width(), base.height()));
        });
        if self.r != avant {
            self.sale = true;
        }
        if self.sale || self.tex.is_none() {
            if let Some(i) = self.resultat() {
                self.tex = Some(texture(ui.ctx(), &i, "editeur"));
            }
            self.sale = false;
        }
        let Some(t) = self.tex.clone() else { return };
        let (l, h) = (self.base.as_ref().unwrap().width(), self.base.as_ref().unwrap().height());
        let (zone, e, rep) = afficher(ui, &t, l, h);
        let vers_img = |p: Pos2| egui::pos2(((p.x - zone.left()) / e).clamp(0.0, l as f32), ((p.y - zone.top()) / e).clamp(0.0, h as f32));
        if self.mode_recadre {
            if rep.drag_started() {
                self.recadre = rep.interact_pointer_pos().map(|p| (vers_img(p), vers_img(p)));
            }
            if let (Some((a, _)), Some(p)) = (self.recadre, rep.interact_pointer_pos()) {
                if rep.dragged() {
                    self.recadre = Some((a, vers_img(p)));
                }
            }
            if let Some((a, b)) = self.recadre {
                let r = Rect::from_two_pos(zone.min + a.to_vec2() * e, zone.min + b.to_vec2() * e);
                ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(2.0f32, Color32::from_rgb(255, 95, 162)), egui::StrokeKind::Middle);
                if rep.drag_stopped() && r.width() > 4.0 && r.height() > 4.0 {
                    self.figer();
                    let (x0, y0) = (a.x.min(b.x) as u32, a.y.min(b.y) as u32);
                    let (w, hh) = ((a.x - b.x).abs() as u32, (a.y - b.y).abs() as u32);
                    self.base = self.base.take().map(|bimg| imageops::crop_imm(&bimg, x0, y0, w.max(1), hh.max(1)).to_image());
                    self.recadre = None;
                    self.mode_recadre = false;
                    self.sale = true;
                }
            }
        } else if rep.clicked() && !self.texte.trim().is_empty() {
            if self.police.is_none() {
                self.police = police(&["segoeuib.ttf", "arialbd.ttf", "arial.ttf"]);
            }
            if let (Some(f), Some(p)) = (self.police.take(), rep.interact_pointer_pos()) {
                let pos = vers_img(p);
                let t = self.texte.clone();
                let (taille, c) = (self.taille_texte, self.couleur);
                self.figer();
                if let Some(b) = self.base.as_mut() {
                    ecrire(b, &f, taille, pos.x, pos.y - taille / 2.0, &t, c, Some(([0, 0, 0], (taille / 24.0).ceil() as i32)));
                }
                self.police = Some(f);
                self.sale = true;
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noir_et_blanc() {
        let r = appliquer_reglages(&RgbaImage::from_pixel(1, 1, image::Rgba([100, 150, 200, 255])), Reglages { saturation: 0.0, ..Default::default() });
        let g = r.get_pixel(0, 0);
        assert!(g[0] == g[1] && g[1] == g[2]);
    }
}
