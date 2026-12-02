//! Économiseur d'écran : les fonds japonais qui défilent avec les effets (pétales, pluie, neige, lucioles)
//! et une horloge. Installé comme vrai économiseur Windows : copie d'Outils.exe en %APPDATA%\Outils\Outils.scr,
//! que Windows lance avec « /s » après le délai d'inactivité. Réglages dans %APPDATA%\Outils\economiseur.json.
use crate::pressepapiers::{civil, decalage, maintenant_utc};
use crate::theme::Theme;
use eframe::egui::{self, Color32};
use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Reglages {
    pub actif: bool,
    pub minutes: u32,
    pub horloge: bool,
    pub secondes_image: u32,
    pub aleatoire: bool,
    pub dossier_fonds: PathBuf, // écrit par Outils (l'économiseur tourne depuis une copie ailleurs)
    /// 0 : les fonds, 1 : pluie de lettres vertes, 2 : aquarium, 3 : feu de camp
    pub scene: u8,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages { actif: false, minutes: 10, horloge: true, secondes_image: 30, aleatoire: true, dossier_fonds: PathBuf::new(), scene: 0 }
    }
}

fn dossier() -> PathBuf {
    crate::outil::racine()
}

fn fichier() -> PathBuf {
    dossier().join("economiseur.json")
}

fn scr() -> PathBuf {
    dossier().join("Outils.scr")
}

fn lire() -> Reglages {
    std::fs::read_to_string(fichier()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// "HH:MM" et "mercredi 18 novembre" en heure locale.
pub fn horloge(utc: i64, off: i64) -> (String, String) {
    const JOURS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
    const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    let l = utc + off;
    let j = l.div_euclid(86400);
    let (_, m, d) = civil(j);
    let s = l.rem_euclid(86400);
    (format!("{:02}:{:02}", s / 3600, s / 60 % 60), format!("{} {d} {}", JOURS[(j + 3).rem_euclid(7) as usize], MOIS[(m - 1) as usize]))
}

fn reg(args: &[&str]) {
    let _ = Command::new("reg.exe").args(args).creation_flags(CREATE_NO_WINDOW).status();
}

const BUREAU: &str = r"HKCU\Control Panel\Desktop";

/// Installe (ou retire) l'économiseur auprès de Windows.
fn appliquer(r: &Reglages) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETSCREENSAVEACTIVE, SPI_SETSCREENSAVETIMEOUT};
    if r.actif {
        copier_scr(true)?;
        reg(&["add", BUREAU, "/v", "SCRNSAVE.EXE", "/t", "REG_SZ", "/f", "/d", &scr().to_string_lossy()]);
        reg(&["add", BUREAU, "/v", "ScreenSaveActive", "/t", "REG_SZ", "/f", "/d", "1"]);
        reg(&["add", BUREAU, "/v", "ScreenSaveTimeOut", "/t", "REG_SZ", "/f", "/d", &(r.minutes.max(1) * 60).to_string()]);
        unsafe {
            SystemParametersInfoW(SPI_SETSCREENSAVETIMEOUT, r.minutes.max(1) * 60, std::ptr::null_mut(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
            SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, 1, std::ptr::null_mut(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        }
    } else {
        reg(&["delete", BUREAU, "/v", "SCRNSAVE.EXE", "/f"]);
        unsafe { SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, 0, std::ptr::null_mut(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
    }
    Ok(())
}

/// Copie Outils.exe en Outils.scr (si absent, ou différent après une mise à jour).
fn copier_scr(forcer: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if exe == scr() {
        return Ok(());
    }
    let taille = |p: &PathBuf| p.metadata().map(|m| m.len()).ok();
    if forcer || taille(&exe) != taille(&scr()) {
        std::fs::create_dir_all(dossier()).map_err(|e| e.to_string())?;
        std::fs::copy(&exe, scr()).map_err(|e| format!("copie de l'économiseur : {e}"))?;
    }
    Ok(())
}

// ---------- l'économiseur lui-même (Outils.scr /s) ----------

struct Ecran {
    theme: Theme,
    r: Reglages,
    images: Vec<PathBuf>,
    index: usize,
    change: Instant,
    debut: Instant,
    souris: Option<egui::Pos2>,
}

impl eframe::App for Ecran {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.images.is_empty() && (self.theme.image().is_none() || self.change.elapsed() >= Duration::from_secs(self.r.secondes_image.max(5) as u64)) {
            self.index = if self.r.aleatoire && self.images.len() > 1 {
                let mut i = (crate::pressepapiers::maintenant_utc() as usize).wrapping_mul(2_654_435_761) % self.images.len();
                if i == self.index {
                    i = (i + 1) % self.images.len();
                }
                i
            } else {
                self.index.wrapping_add(1) % self.images.len()
            };
            self.theme.choisir_image(Some(self.images[self.index].clone()));
            self.change = Instant::now();
        }
        if self.r.scene == 0 {
            self.theme.peindre(ctx);
        } else {
            scene(ctx, self.r.scene, self.debut.elapsed().as_secs_f32());
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
        if self.r.horloge {
            let (h, d) = horloge(maintenant_utc(), decalage());
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("horloge")));
            let e = ctx.screen_rect();
            let pos = egui::pos2(e.left() + 70.0, e.bottom() - 90.0);
            for (dx, c) in [(3.0, Color32::from_black_alpha(140)), (0.0, Color32::from_rgb(255, 235, 245))] {
                p.text(pos + egui::vec2(dx, dx), egui::Align2::LEFT_BOTTOM, &h, egui::FontId::proportional(110.0), c);
                p.text(pos + egui::vec2(6.0 + dx, 30.0 + dx), egui::Align2::LEFT_BOTTOM, &d, egui::FontId::proportional(30.0), c);
            }
        }
        // n'importe quelle action ferme l'économiseur (après une petite seconde, le temps que tout se pose)
        let fermer = self.debut.elapsed() > Duration::from_millis(800) && ctx.input(|i| {
            let bouge = match (i.pointer.latest_pos(), self.souris) {
                (Some(p), Some(s)) => p.distance(s) > 10.0,
                _ => false,
            };
            bouge || i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::MouseWheel { .. }))
        });
        if self.souris.is_none() {
            self.souris = ctx.input(|i| i.pointer.latest_pos());
        }
        if fermer {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

/// Petit hasard fixe (même résultat pour les mêmes nombres) : les scènes n'ont pas d'état à garder.
fn h(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 10_000) as f32 / 10_000.0
}

/// Scènes animées dessinées à la volée : pluie de lettres (1), aquarium (2), feu de camp (3).
fn scene(ctx: &egui::Context, n: u8, t: f32) {
    use egui::{pos2, vec2, Align2, FontId, Rect, Shape, Stroke};
    let e = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    let (l, ht) = (e.width(), e.height());
    match n {
        1 => {
            p.rect_filled(e, 0.0, Color32::BLACK);
            let lettres: Vec<char> = "アイウエオカキクケコサシスセソタチツテトナニヌネノ0123456789ABCDEFXYZ".chars().collect();
            let pas = 20.0;
            let colonnes = (l / pas) as u32 + 1;
            let lignes = (ht / pas) as u32 + 1;
            for c in 0..colonnes {
                let vitesse = 6.0 + h(c, 1) * 14.0;
                let longueur = 8 + (h(c, 2) * 22.0) as u32;
                let tete = ((t * vitesse + h(c, 3) * 200.0) as u32) % (lignes + longueur + 10);
                for k in 0..longueur {
                    let Some(ligne) = tete.checked_sub(k) else { break };
                    if ligne >= lignes {
                        continue;
                    }
                    let ch = lettres[(h(c * 131 + ligne, (t * 3.0) as u32 / (1 + k % 3)) * lettres.len() as f32) as usize % lettres.len()];
                    let c32 = if k == 0 { Color32::from_rgb(220, 255, 220) } else { Color32::from_rgba_unmultiplied(40, 230, 90, (255.0 * (1.0 - k as f32 / longueur as f32)) as u8) };
                    p.text(pos2(e.left() + c as f32 * pas, e.top() + ligne as f32 * pas), Align2::LEFT_TOP, ch, FontId::monospace(17.0), c32);
                }
            }
        }
        2 => {
            for k in 0..20 {
                let y0 = e.top() + ht * k as f32 / 20.0;
                let f = k as f32 / 20.0;
                p.rect_filled(Rect::from_min_size(pos2(e.left(), y0), vec2(l, ht / 20.0 + 1.0)), 0.0, Color32::from_rgb((20.0 + 10.0 * (1.0 - f)) as u8, (110.0 - 70.0 * f) as u8, (190.0 - 90.0 * f) as u8));
            }
            // rayons de lumière
            for k in 0..5 {
                let x = e.left() + l * (0.1 + 0.2 * k as f32) + (t * 0.3 + k as f32).sin() * 40.0;
                p.add(Shape::convex_polygon(vec![pos2(x, e.top()), pos2(x + 60.0, e.top()), pos2(x + 160.0, e.bottom()), pos2(x + 40.0, e.bottom())], Color32::from_white_alpha(10), Stroke::NONE));
            }
            p.rect_filled(Rect::from_min_max(pos2(e.left(), e.bottom() - 70.0), e.max), 0.0, Color32::from_rgb(200, 180, 120));
            for k in 0..30 {
                let x = e.left() + l * h(k, 9);
                let base = pos2(x, e.bottom() - 60.0);
                let mut pts = vec![base];
                for s in 1..8 {
                    pts.push(pos2(x + (t * 1.2 + s as f32 * 0.6 + k as f32).sin() * s as f32 * 3.0, base.y - s as f32 * (20.0 + h(k, 4) * 20.0)));
                }
                p.add(Shape::line(pts, Stroke::new(5.0_f32, Color32::from_rgb(40, 140 + (h(k, 5) * 60.0) as u8, 70))));
            }
            for k in 0..14u32 {
                let vitesse = 30.0 + h(k, 1) * 80.0;
                let sens = if h(k, 2) < 0.5 { 1.0 } else { -1.0 };
                let largeur = l + 300.0;
                let x = e.left() - 150.0 + ((t * vitesse + h(k, 3) * largeur) % largeur);
                let x = if sens > 0.0 { x } else { e.right() + e.left() - x };
                let y = e.top() + ht * (0.15 + 0.6 * h(k, 4)) + (t * 0.8 + k as f32).sin() * 20.0;
                let taille = 14.0 + h(k, 5) * 26.0;
                let c = [Color32::from_rgb(255, 140, 40), Color32::from_rgb(250, 220, 60), Color32::from_rgb(90, 200, 250), Color32::from_rgb(240, 90, 150), Color32::from_rgb(160, 240, 120)][k as usize % 5];
                let queue = (t * 8.0 + k as f32).sin() * taille * 0.2;
                p.add(Shape::convex_polygon(vec![pos2(x - sens * taille * 0.9, y), pos2(x - sens * taille * 1.6, y - taille * 0.5 + queue), pos2(x - sens * taille * 1.6, y + taille * 0.5 + queue)], c, Stroke::NONE));
                p.add(Shape::ellipse_filled(pos2(x, y), vec2(taille, taille * 0.55), c));
                p.circle_filled(pos2(x + sens * taille * 0.55, y - taille * 0.12), taille * 0.12, Color32::WHITE);
                p.circle_filled(pos2(x + sens * taille * 0.6, y - taille * 0.12), taille * 0.06, Color32::BLACK);
            }
            for k in 0..40u32 {
                let x = e.left() + l * h(k, 7) + (t * 2.0 + k as f32).sin() * 6.0;
                let y = e.bottom() - ((t * (40.0 + h(k, 8) * 60.0) + h(k, 6) * ht) % ht);
                p.circle_stroke(pos2(x, y), 2.0 + h(k, 10) * 5.0, Stroke::new(1.5_f32, Color32::from_white_alpha(120)));
            }
        }
        _ => {
            p.rect_filled(e, 0.0, Color32::from_rgb(8, 10, 25));
            for k in 0..150u32 {
                let a = (0.5 + 0.5 * (t * (1.0 + h(k, 3) * 3.0) + k as f32).sin()) * 200.0;
                p.circle_filled(pos2(e.left() + l * h(k, 1), e.top() + ht * 0.6 * h(k, 2)), 1.2, Color32::from_white_alpha(a as u8));
            }
            let sol = e.bottom() - ht * 0.18;
            p.rect_filled(Rect::from_min_max(pos2(e.left(), sol), e.max), 0.0, Color32::from_rgb(20, 25, 20));
            let c = pos2(e.center().x, sol + 10.0);
            // lueur au sol
            for r in (1..12).rev() {
                p.add(Shape::ellipse_filled(c, vec2(r as f32 * 40.0, r as f32 * 9.0), Color32::from_rgba_unmultiplied(255, 120, 30, 6)));
            }
            // bûches
            for (dx, a) in [(-60.0f32, 0.25f32), (60.0, -0.25)] {
                let d = vec2(a.cos(), a.sin()) * 90.0;
                p.line_segment([c + vec2(dx, 0.0) - d, c + vec2(dx, 0.0) + d], Stroke::new(22.0_f32, Color32::from_rgb(90, 55, 30)));
            }
            // flammes : des boules qui montent, rétrécissent et passent du jaune au rouge
            for k in 0..90u32 {
                let vie = (t * (0.9 + h(k, 1) * 0.6) + h(k, 2)) % 1.0;
                let x = c.x + (h(k, 3) - 0.5) * 120.0 * (1.0 - vie) + (t * 6.0 + k as f32).sin() * 10.0 * vie;
                let y = c.y - 20.0 - vie * (180.0 + h(k, 4) * 80.0);
                let r = (1.0 - vie) * (18.0 + h(k, 5) * 16.0);
                let col = Color32::from_rgba_unmultiplied(255, (230.0 * (1.0 - vie)) as u8, (60.0 * (1.0 - vie * 2.0).max(0.0)) as u8, (200.0 * (1.0 - vie)) as u8);
                p.circle_filled(pos2(x, y), r, col);
            }
            // étincelles
            for k in 0..25u32 {
                let vie = (t * (0.4 + h(k, 6) * 0.4) + h(k, 7)) % 1.0;
                let x = c.x + (h(k, 8) - 0.5) * 80.0 + (t * 2.0 + k as f32).sin() * 30.0 * vie;
                let y = c.y - 40.0 - vie * ht * 0.5;
                p.circle_filled(pos2(x, y), 1.8, Color32::from_rgba_unmultiplied(255, 200, 90, (255.0 * (1.0 - vie)) as u8));
            }
        }
    }
    ctx.request_repaint();
}

/// Point d'entrée quand Windows lance Outils.scr /s (ou « Aperçu »).
pub fn lancer() -> eframe::Result {
    let r = lire();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_fullscreen(true).with_decorations(false).with_always_on_top().with_title("Outils - économiseur"),
        ..Default::default()
    };
    eframe::run_native("Outils économiseur", options, Box::new(move |cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let theme = Theme::pour_economiseur(r.dossier_fonds.clone());
        let images = theme.fonds();
        Ok(Box::new(Ecran { theme, r, images, index: usize::MAX, change: Instant::now(), debut: Instant::now(), souris: None }))
    }))
}

// ---------- onglet dans Outils ----------

pub struct Economiseur {
    r: Reglages,
    message: String,
}

impl Economiseur {
    pub fn new(dossier_fonds: PathBuf) -> Self {
        let mut r = lire();
        let mut e = Economiseur { r: r.clone(), message: String::new() };
        if r.dossier_fonds != dossier_fonds {
            r.dossier_fonds = dossier_fonds;
            e.r = r;
            e.enregistrer();
        }
        if e.r.actif {
            let _ = copier_scr(false); // remet à jour la copie après une mise à jour d'Outils
        }
        e
    }

    fn enregistrer(&self) {
        let _ = std::fs::create_dir_all(dossier());
        let _ = std::fs::write(fichier(), serde_json::to_string_pretty(&self.r).unwrap_or_default());
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Économiseur d'écran");
        let avant = self.r.clone();
        ui.checkbox(&mut self.r.actif, "Utiliser l'économiseur d'Outils");
        ui.horizontal(|ui| {
            ui.label("Après");
            ui.add(egui::DragValue::new(&mut self.r.minutes).range(1..=240).suffix(" min"));
            ui.label("sans toucher au PC");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Montrer :");
            for (k, n) in ["🖼 Mes fonds", "💚 Pluie de lettres", "🐠 Aquarium", "🔥 Feu de camp"].iter().enumerate() {
                ui.selectable_value(&mut self.r.scene, k as u8, *n);
            }
        });
        ui.checkbox(&mut self.r.horloge, "Afficher l'heure et la date");
        ui.horizontal(|ui| {
            ui.label("Changer d'image toutes les");
            ui.add(egui::DragValue::new(&mut self.r.secondes_image).range(5..=600).suffix(" s"));
            ui.checkbox(&mut self.r.aleatoire, "dans le désordre");
        });
        ui.weak("Les images viennent du dossier des fonds (onglet Personnaliser) ; les effets (pétales, pluie, neige, lucioles) et l'assombrissement aussi.");
        ui.horizontal(|ui| {
            if ui.button("👁 Aperçu").on_hover_text("Bouge la souris ou appuie sur une touche pour quitter").clicked() {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = Command::new(exe).arg("/s").spawn();
                }
            }
            if ui.button("Réglages Windows de l'écran de veille").clicked() {
                let _ = Command::new("control.exe").arg("desk.cpl,,@screensaver").spawn();
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if self.r != avant {
            self.message = match appliquer(&self.r) {
                Ok(()) if self.r.actif => format!("Économiseur actif après {} min d'inactivité.", self.r.minutes),
                Ok(()) => "Économiseur désactivé.".into(),
                Err(e) => format!("Échec : {e}"),
            };
            self.enregistrer();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heure_et_date() {
        let utc = crate::pressepapiers::jours(2026, 11, 18) * 86400 + 19 * 3600 + 5 * 60;
        assert_eq!(horloge(utc, 3600), ("20:05".to_string(), "mercredi 18 novembre".to_string()));
    }
}
