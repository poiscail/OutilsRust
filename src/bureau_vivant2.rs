//! Réinventer le PC, suite : curseur de souris dessiné (140), mini-calculatrice flottante (167),
//! fenêtres perdues hors de l'écran et ramenées au centre (168, 169), thème sonore de Windows (184).
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Color32, RichText, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn dossier() -> PathBuf {
    crate::outil::base().join("bureau_vivant")
}

fn reg_texte(cle: &str, nom: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let (c, v) = (w(cle), w(nom));
        let mut n = 0u32;
        if RegGetValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND, std::ptr::null_mut(), std::ptr::null_mut(), &mut n) != 0 {
            return None;
        }
        let mut b = vec![0u16; n as usize / 2 + 1];
        if RegGetValueW(HKEY_CURRENT_USER, c.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut n) != 0 {
            return None;
        }
        let l = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        Some(String::from_utf16_lossy(&b[..l]))
    }
}

fn reg_ecrire_texte(cle: &str, nom: &str, valeur: &str) {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let (c, v, d) = (w(cle), w(nom), w(valeur));
        let nom_ptr = if nom.is_empty() { std::ptr::null() } else { v.as_ptr() };
        RegSetKeyValueW(HKEY_CURRENT_USER, c.as_ptr(), nom_ptr, REG_SZ, d.as_ptr().cast(), (d.len() * 2) as u32);
    }
}

// ---------------------------------------------------------------------------------------------------
// 140 · Curseur de souris dessiné par toi
// ---------------------------------------------------------------------------------------------------

const TC: usize = 32;
const PALETTE: [[u8; 4]; 12] = [
    [0, 0, 0, 0], [0, 0, 0, 255], [255, 255, 255, 255], [230, 60, 60, 255], [250, 160, 40, 255], [250, 220, 60, 255],
    [80, 190, 90, 255], [60, 150, 240, 255], [150, 90, 230, 255], [250, 120, 190, 255], [130, 80, 40, 255], [140, 140, 150, 255],
];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Dessin {
    px: Vec<u8>,
    pointe: (u16, u16),
    ancien: Option<String>,
}

impl Default for Dessin {
    fn default() -> Self {
        // une flèche de départ, à modifier
        let mut px = vec![0u8; TC * TC];
        for y in 0..20 {
            for x in 0..=y.min(13) {
                let bord = x == 0 || x == y.min(13) || y == 19;
                if y < 20 && x <= y {
                    px[y * TC + x] = if bord { 1 } else { 2 };
                }
            }
        }
        Dessin { px, pointe: (0, 0), ancien: None }
    }
}

/// Fichier .cur (image 32 bits + masque), avec le point actif.
fn fichier_cur(d: &Dessin) -> Vec<u8> {
    let mut v = vec![];
    let taille_image = 40 + TC * TC * 4 + TC * 4;
    v.extend(0u16.to_le_bytes());
    v.extend(2u16.to_le_bytes()); // curseur
    v.extend(1u16.to_le_bytes());
    v.extend([TC as u8, TC as u8, 0, 0]);
    v.extend(d.pointe.0.to_le_bytes());
    v.extend(d.pointe.1.to_le_bytes());
    v.extend((taille_image as u32).to_le_bytes());
    v.extend(22u32.to_le_bytes());
    // BITMAPINFOHEADER (hauteur doublée : image + masque)
    v.extend(40u32.to_le_bytes());
    v.extend((TC as i32).to_le_bytes());
    v.extend((TC as i32 * 2).to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(32u16.to_le_bytes());
    v.extend([0u8; 24]);
    for y in (0..TC).rev() {
        for x in 0..TC {
            let c = PALETTE[d.px[y * TC + x] as usize % PALETTE.len()];
            v.extend([c[2], c[1], c[0], c[3]]);
        }
    }
    for y in (0..TC).rev() {
        let mut ligne = [0u8; 4];
        for x in 0..TC {
            if d.px[y * TC + x] == 0 {
                ligne[x / 8] |= 0x80 >> (x % 8);
            }
        }
        v.extend(ligne);
    }
    v
}

fn appliquer_curseurs() {
    unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
}

pub struct Curseur {
    d: Dessin,
    couleur: u8,
    mode_pointe: bool,
    message: String,
}

impl Curseur {
    pub fn new() -> Self {
        Curseur { d: charger("curseur_dessin"), couleur: 1, mode_pointe: false, message: String::new() }
    }
}

impl Outil for Curseur {
    fn nom(&self) -> &'static str {
        "🖱 Mon curseur de souris"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dessine ton curseur de souris");
        ui.weak("Clic gauche pour peindre, clic droit pour effacer. Puis choisis le point qui « clique » (la pointe).");
        let avant = self.d.px.clone();
        ui.horizontal_wrapped(|ui| {
            for (k, c) in PALETTE.iter().enumerate() {
                let (r, rep) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                if k == 0 {
                    ui.painter().rect_filled(r, 4.0, Color32::from_gray(200));
                    ui.painter().line_segment([r.left_bottom(), r.right_top()], egui::Stroke::new(2.0_f32, Color32::RED));
                } else {
                    ui.painter().rect_filled(r, 4.0, Color32::from_rgb(c[0], c[1], c[2]));
                }
                if self.couleur as usize == k {
                    ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(3.0_f32, Color32::from_rgb(255, 200, 0)), egui::StrokeKind::Outside);
                }
                if rep.clicked() {
                    self.couleur = k as u8;
                    self.mode_pointe = false;
                }
            }
            ui.toggle_value(&mut self.mode_pointe, "🎯 Placer la pointe");
        });
        ui.horizontal(|ui| {
            let case = 12.0;
            let (r, rep) = ui.allocate_exact_size(Vec2::splat(case * TC as f32), egui::Sense::click_and_drag());
            let p = ui.painter_at(r);
            for y in 0..TC {
                for x in 0..TC {
                    let rr = egui::Rect::from_min_size(r.min + Vec2::new(x as f32, y as f32) * case, Vec2::splat(case));
                    let damier = if (x + y) % 2 == 0 { Color32::from_gray(225) } else { Color32::from_gray(240) };
                    let c = PALETTE[self.d.px[y * TC + x] as usize % PALETTE.len()];
                    p.rect_filled(rr, 0.0, if c[3] == 0 { damier } else { Color32::from_rgb(c[0], c[1], c[2]) });
                }
            }
            let pp = r.min + Vec2::new(self.d.pointe.0 as f32 + 0.5, self.d.pointe.1 as f32 + 0.5) * case;
            p.circle_stroke(pp, case * 0.8, egui::Stroke::new(2.0_f32, Color32::RED));
            if let Some(pos) = rep.interact_pointer_pos() {
                let (x, y) = (((pos.x - r.min.x) / case) as usize, ((pos.y - r.min.y) / case) as usize);
                if x < TC && y < TC {
                    if self.mode_pointe {
                        if rep.clicked() {
                            self.d.pointe = (x as u16, y as u16);
                            self.mode_pointe = false;
                            enregistrer("curseur_dessin", &self.d);
                        }
                    } else if ui.input(|i| i.pointer.secondary_down()) {
                        self.d.px[y * TC + x] = 0;
                    } else if ui.input(|i| i.pointer.primary_down()) {
                        self.d.px[y * TC + x] = self.couleur;
                    }
                }
            }
            ui.vertical(|ui| {
                ui.label("Aperçu :");
                let (r, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 4.0, Color32::from_rgb(70, 110, 160));
                for y in 0..TC {
                    for x in 0..TC {
                        let c = PALETTE[self.d.px[y * TC + x] as usize % PALETTE.len()];
                        if c[3] > 0 {
                            ui.painter().rect_filled(egui::Rect::from_min_size(r.min + Vec2::new(x as f32, y as f32) * 2.0, Vec2::splat(2.0)), 0.0, Color32::from_rgb(c[0], c[1], c[2]));
                        }
                    }
                }
                ui.add_space(10.0);
                if ui.button(RichText::new("✔ Utiliser ce curseur").size(16.0)).clicked() {
                    let f = dossier().join("mon_curseur.cur");
                    let _ = std::fs::create_dir_all(dossier());
                    match std::fs::write(&f, fichier_cur(&self.d)) {
                        Ok(_) => {
                            if self.d.ancien.is_none() {
                                self.d.ancien = Some(reg_texte(r"Control Panel\Cursors", "Arrow").unwrap_or_default());
                            }
                            reg_ecrire_texte(r"Control Panel\Cursors", "Arrow", &f.display().to_string());
                            appliquer_curseurs();
                            enregistrer("curseur_dessin", &self.d);
                            self.message = "Ton curseur est en place !".into();
                        }
                        Err(e) => self.message = e.to_string(),
                    }
                }
                if self.d.ancien.is_some() && ui.button("↩ Remettre le curseur normal").clicked() {
                    let a = self.d.ancien.take().unwrap_or_default();
                    reg_ecrire_texte(r"Control Panel\Cursors", "Arrow", &a);
                    appliquer_curseurs();
                    enregistrer("curseur_dessin", &self.d);
                    self.message = "Curseur d'origine remis".into();
                }
                if ui.button("🗑 Tout effacer").clicked() {
                    self.d.px = vec![0; TC * TC];
                }
                if ui.button("➡ Repartir de la flèche").clicked() {
                    self.d.px = Dessin::default().px;
                    self.d.pointe = (0, 0);
                }
                ui.label(&self.message);
            });
        });
        if self.d.px != avant && !ui.input(|i| i.pointer.any_down()) {
            enregistrer("curseur_dessin", &self.d);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// 167 · Mini-calculatrice flottante
// ---------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Calc {
    saisie: String,
    historique: Vec<String>,
}

pub struct Calculette {
    ouverte: bool,
    c: Arc<Mutex<Calc>>,
    fermee: Arc<Mutex<bool>>,
}

impl Calculette {
    pub fn new() -> Self {
        Calculette { ouverte: charger("calculette_ouverte"), c: Arc::default(), fermee: Arc::default() }
    }
}

fn calculette_ui(ctx: &egui::Context, c: &mut Calc) {
    egui::CentralPanel::default().show(ctx, |ui| {
        for h in c.historique.iter().rev().take(3).rev() {
            ui.weak(h);
        }
        let rep = ui.add(egui::TextEdit::singleline(&mut c.saisie).hint_text("12*3+4").desired_width(f32::INFINITY).font(egui::TextStyle::Heading));
        let res = crate::quotidien3::calculer(&c.saisie);
        if let Ok(v) = &res {
            let t = if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", *v as i64) } else { format!("{v:.6}").trim_end_matches('0').trim_end_matches('.').to_string() };
            ui.label(RichText::new(format!("= {t}")).size(20.0).strong());
            if rep.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                c.historique.push(format!("{} = {t}", c.saisie));
                c.saisie = t;
                rep.request_focus();
            }
        }
        let touches = ["7", "8", "9", "/", "4", "5", "6", "*", "1", "2", "3", "-", "0", ",", "C", "+"];
        egui::Grid::new("pave").spacing([4.0, 4.0]).show(ui, |ui| {
            for (k, t) in touches.iter().enumerate() {
                if ui.add(egui::Button::new(RichText::new(*t).size(16.0)).min_size(Vec2::new(40.0, 28.0))).clicked() {
                    if *t == "C" {
                        c.saisie.clear();
                    } else {
                        c.saisie.push_str(t);
                    }
                }
                if k % 4 == 3 {
                    ui.end_row();
                }
            }
        });
    });
}

impl Outil for Calculette {
    fn nom(&self) -> &'static str {
        "🧮 Calculette flottante"
    }
    fn cat(&self) -> Cat {
        Cat::Quotidien
    }
    fn tic(&mut self, ctx: &egui::Context) {
        if !self.ouverte {
            return;
        }
        if std::mem::take(&mut *self.fermee.lock().unwrap()) {
            self.ouverte = false;
            enregistrer("calculette_ouverte", &false);
            return;
        }
        let (c, fermee) = (self.c.clone(), self.fermee.clone());
        ctx.show_viewport_deferred(
            egui::ViewportId::from_hash_of("calculette"),
            egui::ViewportBuilder::default().with_title("🧮 Calculette").with_inner_size([230.0, 300.0]).with_always_on_top().with_resizable(false),
            move |ctx, _| {
                if ctx.input(|i| i.viewport().close_requested()) {
                    *fermee.lock().unwrap() = true;
                    return;
                }
                calculette_ui(ctx, &mut c.lock().unwrap());
            },
        );
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Calculette flottante");
        ui.label("Une petite calculatrice toujours au-dessus des autres fenêtres, pour faire un calcul sans quitter ton jeu ou ta page.");
        let t = if self.ouverte { "Fermer la calculette" } else { "🧮 Ouvrir la calculette" };
        if ui.button(RichText::new(t).size(18.0)).clicked() {
            self.ouverte = !self.ouverte;
            enregistrer("calculette_ouverte", &self.ouverte);
        }
        ui.weak("Elle accepte les parenthèses, ^, %, sqrt, sin, cos, pi… Entrée garde le résultat pour continuer. Elle revient au prochain démarrage si tu la laisses ouverte.");
    }
}

// ---------------------------------------------------------------------------------------------------
// 168 · Fenêtres hors de l'écran, 169 · les ramener au centre
// ---------------------------------------------------------------------------------------------------

struct Fen {
    h: isize,
    titre: String,
    rect: RECT,
    visible: f32,
}

fn fenetres() -> Vec<Fen> {
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe extern "system" fn rappel(h: HWND, l: LPARAM) -> i32 {
        let v = &mut *(l as *mut Vec<HWND>);
        if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 && (GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) == 0 {
            v.push(h);
        }
        1
    }
    let mut hs: Vec<HWND> = vec![];
    unsafe { EnumWindows(Some(rappel), &mut hs as *mut Vec<HWND> as isize) };
    let mut v = vec![];
    for h in hs {
        unsafe {
            let mut r: RECT = std::mem::zeroed();
            if GetWindowRect(h, &mut r) == 0 || IsIconic(h) != 0 {
                continue;
            }
            let mut b = [0u16; 200];
            let n = GetWindowTextW(h, b.as_mut_ptr(), 200);
            let titre = String::from_utf16_lossy(&b[..n.max(0) as usize]);
            if titre == "Program Manager" {
                continue;
            }
            // part de la fenêtre visible sur l'écran le plus proche
            let m = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(m, &mut mi);
            let e = mi.rcMonitor;
            let (l, t) = (r.left.max(e.left), r.top.max(e.top));
            let (d, ba) = (r.right.min(e.right), r.bottom.min(e.bottom));
            let aire = ((r.right - r.left).max(1) * (r.bottom - r.top).max(1)) as f32;
            let vis = if d > l && ba > t { ((d - l) * (ba - t)) as f32 / aire } else { 0.0 };
            v.push(Fen { h: h as isize, titre, rect: r, visible: vis });
        }
    }
    v
}

/// Remet la fenêtre au milieu de l'écran principal, à une taille raisonnable.
fn ramener(h: isize) {
    let (g, hh, d, b) = crate::calque::zone_travail();
    unsafe {
        let h = h as HWND;
        if IsZoomed(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut r);
        let (lw, lh) = (((r.right - r.left).max(300)).min(d - g - 40), ((r.bottom - r.top).max(200)).min(b - hh - 40));
        SetWindowPos(h, std::ptr::null_mut(), g + (d - g - lw) / 2, hh + (b - hh - lh) / 2, lw, lh, SWP_NOZORDER);
        SetForegroundWindow(h);
    }
}

pub struct FenetresPerdues {
    liste: Vec<Fen>,
    lu: Instant,
    plus_tard: Option<Instant>,
    message: String,
}

impl FenetresPerdues {
    pub fn new() -> Self {
        FenetresPerdues { liste: fenetres(), lu: Instant::now(), plus_tard: None, message: String::new() }
    }
}

impl Outil for FenetresPerdues {
    fn nom(&self) -> &'static str {
        "🪟 Fenêtres perdues"
    }
    fn cat(&self) -> Cat {
        Cat::Systeme
    }
    fn tic(&mut self, _: &egui::Context) {
        if self.plus_tard.is_some_and(|t| t.elapsed() > Duration::from_secs(3)) {
            self.plus_tard = None;
            let h = unsafe { GetForegroundWindow() };
            if !h.is_null() {
                ramener(h as isize);
                self.message = "Fenêtre active ramenée au centre".into();
            }
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.lu.elapsed() > Duration::from_secs(2) {
            self.liste = fenetres();
            self.lu = Instant::now();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        ui.heading("Fenêtres perdues");
        ui.label("Une fenêtre ouverte mais introuvable ? Elle est peut-être sur un écran débranché ou hors du bord.");
        let perdues: Vec<&Fen> = self.liste.iter().filter(|f| f.visible < 0.5).collect();
        ui.horizontal_wrapped(|ui| {
            if !perdues.is_empty() && ui.button(RichText::new(format!("🧲 Ramener les {} fenêtres perdues", perdues.len())).size(16.0)).clicked() {
                for f in &perdues {
                    ramener(f.h);
                }
                self.message = "C'est fait !".into();
            }
            if ui.button("⏱ Ramener la fenêtre active dans 3 s").clicked() {
                self.plus_tard = Some(Instant::now());
                self.message = "Clique vite sur la fenêtre à ramener…".into();
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        ui.separator();
        if perdues.is_empty() {
            ui.label("✔ Aucune fenêtre n'est perdue en ce moment.");
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut tri: Vec<&Fen> = self.liste.iter().collect();
            tri.sort_by(|a, b| a.visible.total_cmp(&b.visible));
            for f in tri {
                ui.horizontal(|ui| {
                    let (icone, c) = if f.visible < 0.05 { ("🚫", Color32::from_rgb(240, 100, 90)) } else if f.visible < 0.5 { ("⚠", Color32::from_rgb(240, 180, 60)) } else { ("✔", Color32::from_rgb(110, 200, 120)) };
                    ui.colored_label(c, format!("{icone} {:.0} % visible", f.visible * 100.0));
                    if ui.small_button("Ramener").clicked() {
                        ramener(f.h);
                    }
                    let t: String = f.titre.chars().take(60).collect();
                    ui.label(t);
                    ui.weak(format!("({}, {})", f.rect.left, f.rect.top));
                });
            }
        });
    }
}

// ---------------------------------------------------------------------------------------------------
// 184 · Thème sonore de Windows (rétro ou spatial)
// ---------------------------------------------------------------------------------------------------

const EVENEMENTS: [(&str, &str); 8] = [
    (".Default", "Bip par défaut"),
    ("SystemAsterisk", "Information"),
    ("SystemExclamation", "Avertissement"),
    ("SystemHand", "Erreur"),
    ("Notification.Default", "Notification"),
    ("DeviceConnect", "Appareil branché"),
    ("DeviceDisconnect", "Appareil débranché"),
    ("WindowsUAC", "Demande d'autorisation"),
];

const THEMES: [&str; 3] = ["🕹 Rétro 8 bits", "🚀 Spatial", "🔔 Clochettes"];
const F: u32 = 44_100;

/// Son d'un événement pour un thème.
fn son(theme: usize, ev: usize) -> Vec<f32> {
    let mut v = vec![];
    fn note(v: &mut Vec<f32>, f: f32, d: f32, forme: u8) {
        let n = (d * F as f32) as usize;
        for i in 0..n {
            let t = i as f32 / F as f32;
            let ph = (t * f).fract();
            let s = match forme {
                0 => if ph < 0.5 { 0.6 } else { -0.6 },                                                     // carré
                1 => (t * f * std::f32::consts::TAU).sin(),                                                  // sinus
                _ => (t * f * std::f32::consts::TAU).sin() * 0.7 + (t * f * 2.76 * std::f32::consts::TAU).sin() * 0.3, // cloche
            };
            let env = match forme {
                2 => (-t * 6.0).exp(),
                _ => (t * 200.0).min(1.0) * ((d - t) * 40.0).clamp(0.0, 1.0),
            };
            v.push(s * env * 0.3);
        }
    }
    // chaque événement a sa petite mélodie (demi-tons au-dessus du la 440)
    let motifs: [&[i32]; 8] = [&[0, 7], &[0, 4, 7], &[7, 3], &[0, -5, -12], &[4, 7, 12], &[0, 4, 7, 12], &[12, 7, 4, 0], &[0, 0, 7]];
    let base = [523.25f32, 440.0, 659.25][theme];
    for &m in motifs[ev % 8] {
        let f = base * 2f32.powf(m as f32 / 12.0);
        match theme {
            0 => note(&mut v, f, 0.08, 0),
            1 => {
                // balayage spatial : la note glisse
                let n = (0.22 * F as f32) as usize;
                let mut ph = 0.0f32;
                for i in 0..n {
                    let t = i as f32 / F as f32;
                    let ff = f * (1.0 + 0.5 * (1.0 - t / 0.22)) * (1.0 + 0.02 * (t * 40.0).sin());
                    ph += ff / F as f32 * std::f32::consts::TAU;
                    let env = (t * 50.0).min(1.0) * ((0.22 - t) * 12.0).clamp(0.0, 1.0);
                    v.push(ph.sin() * env * 0.3);
                }
            }
            _ => note(&mut v, f * 2.0, 0.35, 2),
        }
    }
    if theme == 1 {
        // écho
        let d = (0.18 * F as f32) as usize;
        let n = v.len();
        v.extend(std::iter::repeat_n(0.0, d * 2));
        for i in 0..n + d {
            let x = v[i] * 0.35;
            v[i + d] += x;
        }
    }
    v
}

fn wav(v: &[f32]) -> Vec<u8> {
    let mut b = vec![];
    let n = (v.len() * 2) as u32;
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(F.to_le_bytes());
    b.extend((F * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for s in v {
        b.extend(((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    b
}

fn cle_evenement(ev: &str) -> String {
    format!(r"AppEvents\Schemes\Apps\.Default\{ev}\.Current")
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct ThemeSonore {
    actif: Option<usize>,
    anciens: Vec<(String, String)>,
}

pub struct Sons {
    t: ThemeSonore,
    choisi: usize,
    message: String,
}

impl Sons {
    pub fn new() -> Self {
        let t: ThemeSonore = charger("theme_sonore");
        Sons { choisi: t.actif.unwrap_or(0), t, message: String::new() }
    }
}

fn ecouter(v: Vec<f32>) {
    std::thread::spawn(move || {
        let Ok((_s, h)) = rodio::OutputStream::try_default() else { return };
        let d = v.len() as f32 / F as f32;
        if h.play_raw(rodio::buffer::SamplesBuffer::new(1, F, v)).is_ok() {
            std::thread::sleep(Duration::from_secs_f32(d + 0.2));
        }
    });
}

impl Outil for Sons {
    fn nom(&self) -> &'static str {
        "🔊 Thème sonore de Windows"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Thème sonore de Windows");
        ui.label("Remplace les bips de Windows (erreur, notification, clé branchée…) par des sons rétro, spatiaux ou en clochettes.");
        ui.horizontal(|ui| {
            for (k, n) in THEMES.iter().enumerate() {
                ui.selectable_value(&mut self.choisi, k, RichText::new(*n).size(16.0));
            }
        });
        ui.separator();
        for (k, (_, nom)) in EVENEMENTS.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.small_button("▶").clicked() {
                    ecouter(son(self.choisi, k));
                }
                ui.label(*nom);
            });
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button(RichText::new(format!("✔ Utiliser « {} »", THEMES[self.choisi])).size(16.0)).clicked() {
                let d = dossier().join("sons").join(self.choisi.to_string());
                let _ = std::fs::create_dir_all(&d);
                if self.t.anciens.is_empty() {
                    self.t.anciens = EVENEMENTS.iter().map(|(e, _)| (e.to_string(), reg_texte(&cle_evenement(e), "").unwrap_or_default())).collect();
                }
                let mut ok = true;
                for (k, (e, _)) in EVENEMENTS.iter().enumerate() {
                    let f = d.join(format!("{e}.wav"));
                    ok &= std::fs::write(&f, wav(&son(self.choisi, k))).is_ok();
                    reg_ecrire_texte(&cle_evenement(e), "", &f.display().to_string());
                }
                self.t.actif = Some(self.choisi);
                enregistrer("theme_sonore", &self.t);
                self.message = if ok { "Thème en place ! Essaie de brancher une clé USB.".into() } else { "Certains sons n'ont pas pu être écrits.".into() };
            }
            if self.t.actif.is_some() && ui.button("↩ Sons d'origine").clicked() {
                for (e, ancien) in &self.t.anciens {
                    reg_ecrire_texte(&cle_evenement(e), "", ancien);
                }
                self.t = ThemeSonore::default();
                enregistrer("theme_sonore", &self.t);
                self.message = "Sons de Windows remis".into();
            }
        });
        if let Some(a) = self.t.actif {
            ui.label(format!("Thème actuel : {}", THEMES[a]));
        }
        ui.label(&self.message);
    }
}
