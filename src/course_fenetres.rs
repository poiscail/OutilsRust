//! 🏁 Course de fenêtres : les fenêtres ouvertes sur ton PC deviennent des voitures (avec leur vraie
//! miniature sous Windows) et font la course. Tu paries sur une gagnante ; à l'arrivée, la gagnante
//! passe devant toutes les autres fenêtres.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};
use std::time::Instant;

struct Voiture {
    nom: String,
    h: isize,
    couleur: Color32,
    vitesse: f32,
    pos: f32,
    effet: f32,
    turbo: f32,
    arrivee: Option<f32>,
    tex: Option<egui::TextureHandle>,
}

const TOURS: f32 = 3.0;

/// Fenêtres ouvertes : (handle, titre). Sans Windows : celles que `wmctrl` connaît, sinon des pilotes inventés.
fn fenetres() -> Vec<(isize, String)> {
    #[cfg(windows)]
    {
        crate::bureau_infini::fenetres::liste().into_iter().map(|(h, t, _)| (h, t)).collect()
    }
    #[cfg(not(windows))]
    {
        let v: Vec<(isize, String)> = std::process::Command::new("wmctrl").arg("-l").output().ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| {
                let mut p = l.splitn(4, char::is_whitespace).filter(|x| !x.is_empty());
                let h = isize::from_str_radix(p.next()?.trim_start_matches("0x"), 16).ok()?;
                let _ = (p.next(), p.next());
                Some((h, p.next()?.trim().to_string()))
            }).filter(|(_, t)| !t.is_empty()).collect())
            .unwrap_or_default();
        if v.is_empty() {
            ["Terminal", "Navigateur", "Fichiers", "Musique", "Éditeur de texte", "Calculatrice"].iter().enumerate().map(|(k, n)| (-(k as isize) - 1, n.to_string())).collect()
        } else {
            v
        }
    }
}

fn court(t: &str) -> String {
    // « Document - Bloc-notes » → « Bloc-notes » : la fin du titre donne souvent le nom de l'appli
    let n = t.rsplit([' ', '-', '—', '|']).find(|x| x.len() > 2).unwrap_or(t);
    let n = if t.len() < 20 { t } else { n };
    n.chars().take(18).collect()
}

fn couleur(t: &str) -> Color32 {
    let h = t.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let teinte = (h % 360) as f32 / 360.0;
    egui::ecolor::Hsva::new(teinte, 0.7, 0.95, 1.0).into()
}

pub struct CourseFenetres {
    voitures: Vec<Voiture>,
    pari: Option<usize>,
    en_course: bool,
    chrono: f32,
    tic: Instant,
    journal: Vec<String>,
    points: i64,
    mettre_devant: bool,
}

impl CourseFenetres {
    pub fn new() -> Self {
        let mut c = CourseFenetres { voitures: vec![], pari: None, en_course: false, chrono: 0.0, tic: Instant::now(), journal: vec![], points: charger::<Option<i64>>("course_fenetres_points").unwrap_or(100), mettre_devant: true };
        c.grille();
        c
    }

    /// Nouvelle grille de départ avec les fenêtres du moment (8 au plus).
    fn grille(&mut self) {
        let mut l = fenetres();
        l.truncate(8);
        self.voitures = l.into_iter().map(|(h, t)| Voiture {
            couleur: couleur(&t),
            nom: court(&t),
            h,
            vitesse: 0.16 + hasard(40) as f32 / 1000.0,
            pos: 0.0,
            effet: 0.0,
            turbo: 0.0,
            arrivee: None,
            tex: None,
        }).collect();
        self.pari = None;
        self.en_course = false;
        self.chrono = 0.0;
        self.journal.clear();
    }

    fn avancer(&mut self, dt: f32) {
        self.chrono += dt;
        let mut evts = vec![];
        for v in self.voitures.iter_mut().filter(|v| v.arrivee.is_none()) {
            v.effet = (v.effet - dt).max(0.0);
            if v.effet == 0.0 {
                v.turbo = 0.0;
                // environ un événement toutes les 8 s par voiture, quelle que soit la vitesse d'affichage
                match hasard((8.0 * 8.0 / dt.max(0.001)) as u64) {
                    0..=3 => {
                        v.turbo = 0.9;
                        v.effet = 1.5;
                        evts.push(format!("💨 {} passe en turbo !", v.nom));
                    }
                    4..=6 => {
                        v.turbo = -0.8;
                        v.effet = 1.2;
                        evts.push(format!("🐌 {} ne répond plus… elle ralentit !", v.nom));
                    }
                    7 => {
                        v.turbo = -1.0;
                        v.effet = 0.8;
                        evts.push(format!("💥 {} fait une sortie de piste !", v.nom));
                    }
                    _ => {}
                }
            }
            let bruit = (hasard(100) as f32 / 100.0 - 0.5) * 0.04;
            v.pos += (v.vitesse * (1.0 + v.turbo) + bruit).max(0.0) * dt;
            if v.pos >= TOURS {
                v.pos = TOURS;
                v.arrivee = Some(self.chrono);
            }
        }
        for e in evts {
            self.journal.insert(0, e);
        }
        self.journal.truncate(6);
        if self.voitures.iter().all(|v| v.arrivee.is_some()) {
            self.en_course = false;
            let gagnante = self.classement().first().copied();
            if let Some(g) = gagnante {
                let nom = self.voitures[g].nom.clone();
                let gain = if self.pari == Some(g) { 10 * self.voitures.len() as i64 } else if self.pari.is_some() { -10 } else { 0 };
                self.points += gain;
                enregistrer("course_fenetres_points", &Some(self.points));
                self.journal.insert(0, match gain {
                    g if g > 0 => format!("🏆 {nom} gagne ! Ton pari rapporte {g} points."),
                    g if g < 0 => format!("🏆 {nom} gagne. Pari perdu (−10 points)."),
                    _ => format!("🏆 {nom} gagne !"),
                });
                #[cfg(windows)]
                if self.mettre_devant && self.voitures[g].h > 0 && crate::bureau_infini::fenetres::existe(self.voitures[g].h) {
                    crate::bureau_infini::fenetres::devant(self.voitures[g].h);
                }
            }
        }
    }

    /// Indices des voitures, de la première à la dernière.
    fn classement(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.voitures.len()).collect();
        v.sort_by(|a, b| {
            let (a, b) = (&self.voitures[*a], &self.voitures[*b]);
            match (a.arrivee, b.arrivee) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                _ => b.pos.total_cmp(&a.pos),
            }
        });
        v
    }
}

/// Point sur la piste ovale pour une avancée `t` (1 = un tour) et un couloir.
fn sur_piste(c: Pos2, rx: f32, ry: f32, t: f32, couloir: f32) -> (Pos2, Vec2) {
    let a = t * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    let (rx, ry) = (rx + couloir, ry + couloir);
    let p = c + Vec2::new(a.cos() * rx, a.sin() * ry);
    let d = Vec2::new(-a.sin() * rx, a.cos() * ry).normalized();
    (p, d)
}

impl Outil for CourseFenetres {
    fn nom(&self) -> &'static str {
        "🏁 Course de fenêtres"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = self.tic.elapsed().as_secs_f32().min(0.1);
        self.tic = Instant::now();
        if self.en_course {
            self.avancer(dt);
            ui.ctx().request_repaint();
        }
        #[cfg(windows)]
        for v in self.voitures.iter_mut().filter(|v| v.tex.is_none() && v.h > 0) {
            if let Some(img) = crate::bureau_infini::fenetres::apercu(v.h, 64) {
                v.tex = Some(ui.ctx().load_texture(format!("course_{}", v.h), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR));
            } else {
                v.h = -v.h.abs();
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("Course de fenêtres");
            ui.label(RichText::new(format!("💰 {} points", self.points)).strong());
        });
        if self.voitures.len() < 2 {
            ui.label("Il faut au moins deux fenêtres ouvertes pour faire une course.");
            if ui.button("🔄 Chercher les fenêtres").clicked() {
                self.grille();
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if !self.en_course && self.chrono == 0.0 {
                if ui.add(egui::Button::new(RichText::new("🚦 Départ !").size(17.0)).fill(Color32::from_rgb(40, 120, 70))).clicked() {
                    self.en_course = true;
                    self.journal.insert(0, "🚦 3… 2… 1… Partez !".into());
                }
            } else if !self.en_course && ui.button(RichText::new("🔄 Nouvelle course").size(17.0)).clicked() {
                self.grille();
            }
            #[cfg(windows)]
            ui.checkbox(&mut self.mettre_devant, "La gagnante passe devant les autres fenêtres");
        });
        if self.chrono == 0.0 {
            ui.horizontal_wrapped(|ui| {
                ui.label("Ton pari :");
                for k in 0..self.voitures.len() {
                    let v = &self.voitures[k];
                    if ui.selectable_label(self.pari == Some(k), RichText::new(&v.nom).color(v.couleur)).clicked() {
                        self.pari = Some(k);
                    }
                }
            });
        }
        let w = ui.available_width();
        let h = (w * 0.55).min(ui.available_height() - 120.0).max(180.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 10.0, Color32::from_rgb(40, 110, 50));
        let c = rect.center();
        let n = self.voitures.len() as f32;
        let larg = (h * 0.3 / (n + 1.0)).clamp(10.0, 24.0);
        let (rx, ry) = (rect.width() * 0.5 - larg * (n + 1.0), rect.height() * 0.5 - larg * (n + 1.0));
        let (rx, ry) = (rx.max(40.0), ry.max(20.0));
        // bitume
        let pts = |dec: f32| (0..=64).map(|k| sur_piste(c, rx, ry, k as f32 / 64.0, dec).0).collect::<Vec<_>>();
        p.add(egui::Shape::line(pts(larg * n / 2.0 - larg / 2.0), Stroke::new(larg * n + 6.0, Color32::from_rgb(70, 70, 76))));
        p.add(egui::Shape::closed_line(pts(-larg / 2.0 - 3.0), Stroke::new(2.0_f32, Color32::WHITE)));
        p.add(egui::Shape::closed_line(pts(larg * (n - 0.5) + 3.0), Stroke::new(2.0_f32, Color32::WHITE)));
        // ligne d'arrivée en damier
        for k in 0..(n as usize * 2) {
            let (a, _) = sur_piste(c, rx, ry, 0.0, -larg / 2.0 + k as f32 * larg / 2.0);
            let col = if k % 2 == 0 { Color32::WHITE } else { Color32::BLACK };
            p.rect_filled(egui::Rect::from_min_size(a - Vec2::new(4.0, 0.0), Vec2::new(4.0, larg / 2.0)), 0.0, col);
            p.rect_filled(egui::Rect::from_min_size(a, Vec2::new(4.0, larg / 2.0)), 0.0, if k % 2 == 0 { Color32::BLACK } else { Color32::WHITE });
        }
        // voitures
        for (k, v) in self.voitures.iter().enumerate() {
            let (pt, d) = sur_piste(c, rx, ry, v.pos.rem_euclid(1.0), k as f32 * larg);
            let (lo, la) = (larg * 1.6, larg * 0.9);
            let coins = [pt + d * lo / 2.0 + d.rot90() * la / 2.0, pt + d * lo / 2.0 - d.rot90() * la / 2.0, pt - d * lo / 2.0 - d.rot90() * la / 2.0, pt - d * lo / 2.0 + d.rot90() * la / 2.0];
            p.add(egui::Shape::convex_polygon(coins.to_vec(), v.couleur, Stroke::new(1.0_f32, Color32::BLACK)));
            if let Some(t) = &v.tex {
                p.image(t.id(), egui::Rect::from_center_size(pt, Vec2::splat(la * 0.9)), egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            if v.turbo > 0.0 {
                p.circle_filled(pt - d * lo * 0.8, la * 0.35, Color32::from_rgb(255, 160, 40));
            }
            if w > 420.0 {
                p.text(pt + Vec2::new(0.0, -la), egui::Align2::CENTER_BOTTOM, &v.nom, egui::FontId::proportional(11.0), Color32::WHITE);
            }
        }
        // classement au milieu
        let cl = self.classement();
        for (rang, &k) in cl.iter().enumerate() {
            let v = &self.voitures[k];
            let tour = (v.pos.floor() as i32 + 1).min(TOURS as i32);
            let t = format!("{}. {}{}  {}", rang + 1, if self.pari == Some(k) { "💰 " } else { "" }, v.nom, v.arrivee.map(|a| format!("{a:.1} s")).unwrap_or(format!("tour {tour}/{}", TOURS as i32)));
            p.text(c + Vec2::new(-70.0, (rang as f32 - cl.len() as f32 / 2.0) * 15.0), egui::Align2::LEFT_TOP, t, egui::FontId::proportional(12.0), v.couleur);
        }
        for l in &self.journal {
            ui.label(l);
        }
    }
}
