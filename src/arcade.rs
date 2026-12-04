//! Salle d'arcade : des dizaines de petits jeux d'action rapides (idées 188 à 236).
//! Chaque jeu dessine dans une scène de 640 × 400 « points » mise à l'échelle de la fenêtre.
//! Les jeux eux-mêmes sont dans `arcade1` à `arcade4`.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Key, Painter, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::cell::Cell;
use std::collections::HashMap;
use std::time::Instant;

pub const L: f32 = 640.0;
pub const H: f32 = 400.0;

// ---------------- Hasard rapide ----------------

thread_local! {
    static GRAINE: Cell<u64> = Cell::new(0);
}

/// Nombre au hasard entre 0 et 1.
pub fn rnd() -> f32 {
    GRAINE.with(|g| {
        let mut x = g.get();
        if x == 0 {
            x = hasard(u64::MAX) | 1;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        g.set(x);
        (x >> 40) as f32 / (1u64 << 24) as f32
    })
}

pub fn entre(a: f32, b: f32) -> f32 {
    a + (b - a) * rnd()
}

/// Entier au hasard dans 0..n.
pub fn de(n: usize) -> usize {
    ((rnd() * n as f32) as usize).min(n.saturating_sub(1))
}

// ---------------- Commandes ----------------

/// Une manette : gauche, droite, haut, bas, action. `appui` = vient d'être appuyé.
#[derive(Default, Clone, Copy)]
pub struct Manette {
    pub g: bool,
    pub d: bool,
    pub h: bool,
    pub b: bool,
    pub a: bool,
    pub appui: [bool; 5],
}

impl Manette {
    pub fn ax(&self) -> f32 {
        (self.d as i32 - self.g as i32) as f32
    }
    pub fn ay(&self) -> f32 {
        (self.b as i32 - self.h as i32) as f32
    }
    pub fn action(&self) -> bool {
        self.appui[4]
    }
    fn ou(self, o: Manette) -> Manette {
        let mut appui = self.appui;
        for k in 0..5 {
            appui[k] |= o.appui[k];
        }
        Manette { g: self.g || o.g, d: self.d || o.d, h: self.h || o.h, b: self.b || o.b, a: self.a || o.a, appui }
    }
}

/// Tout ce que le joueur fait pendant une image.
#[derive(Default, Clone)]
pub struct Entree {
    /// Joueur 1 : ZQSD (ou WASD) et Espace.
    pub j1: Manette,
    /// Joueur 2 : flèches et Entrée.
    pub j2: Manette,
    /// Seul : les deux à la fois.
    pub solo: Manette,
    /// Souris (ou doigt) en coordonnées de la scène.
    pub souris: Option<Pos2>,
    /// Bouton gauche tenu dans la scène.
    pub tenu: bool,
    /// Clic (appui) dans la scène.
    pub clic: bool,
    /// Bouton relâché.
    pub lache: bool,
    /// Touches en plus (lettres) appuyées pendant cette image.
    pub touches: Vec<Key>,
    /// Touches en plus tenues.
    pub tenues: Vec<Key>,
    /// Lettres et chiffres tapés pendant cette image.
    pub texte: String,
    /// Clic droit dans la scène.
    pub clic_droit: bool,
    /// Effacer (retour arrière ou Suppr).
    pub efface: bool,
}

impl Entree {
    pub fn tient(&self, k: Key) -> bool {
        self.tenues.contains(&k)
    }
    pub fn appuie(&self, k: Key) -> bool {
        self.touches.contains(&k)
    }
    /// Premier chiffre tapé (1 à 9, ou 0).
    pub fn chiffre(&self) -> Option<u8> {
        self.texte.chars().find_map(|c| c.to_digit(10)).map(|d| d as u8)
    }
    /// Première lettre tapée, en majuscule et sans accent.
    pub fn lettre(&self) -> Option<char> {
        self.texte.chars().find(|c| c.is_alphabetic()).map(|c| sans_accent(c).to_ascii_uppercase())
    }
}

pub fn sans_accent(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'î' | 'ï' | 'Î' | 'Ï' => 'i',
        'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
        'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        _ => c,
    }
}

// ---------------- Dessin ----------------

/// Pinceau qui dessine en coordonnées de scène (640 × 400).
pub struct Toile<'a> {
    pub p: &'a Painter,
    o: Pos2,
    k: f32,
}

impl<'a> Toile<'a> {
    pub fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.o + Vec2::new(x, y) * self.k
    }
    pub fn fond(&self, c: Color32) {
        self.p.rect_filled(Rect::from_min_size(self.o, Vec2::new(L, H) * self.k), 0.0, c);
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.p.rect_filled(Rect::from_min_size(self.pt(x, y), Vec2::new(w, h) * self.k), 0.0, c);
    }
    pub fn rect_rond(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) {
        self.p.rect_filled(Rect::from_min_size(self.pt(x, y), Vec2::new(w, h) * self.k), r * self.k, c);
    }
    pub fn cadre(&self, x: f32, y: f32, w: f32, h: f32, e: f32, c: Color32) {
        self.p.rect_stroke(Rect::from_min_size(self.pt(x, y), Vec2::new(w, h) * self.k), 0.0, Stroke::new(e * self.k, c), egui::StrokeKind::Middle);
    }
    pub fn rond(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_filled(self.pt(x, y), r * self.k, c);
    }
    pub fn cercle(&self, x: f32, y: f32, r: f32, e: f32, c: Color32) {
        self.p.circle_stroke(self.pt(x, y), r * self.k, Stroke::new(e * self.k, c));
    }
    pub fn trait_(&self, x1: f32, y1: f32, x2: f32, y2: f32, e: f32, c: Color32) {
        self.p.line_segment([self.pt(x1, y1), self.pt(x2, y2)], Stroke::new(e * self.k, c));
    }
    pub fn ligne(&self, pts: &[(f32, f32)], e: f32, c: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.p.add(egui::Shape::line(v, Stroke::new(e * self.k, c)));
    }
    pub fn boucle(&self, pts: &[(f32, f32)], e: f32, c: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.p.add(egui::Shape::closed_line(v, Stroke::new(e * self.k, c)));
    }
    /// Polygone plein (convexe).
    pub fn poly(&self, pts: &[(f32, f32)], c: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.p.add(egui::Shape::convex_polygon(v, c, Stroke::NONE));
    }
    pub fn texte(&self, x: f32, y: f32, t: &str, taille: f32, c: Color32) {
        self.p.text(self.pt(x, y), Align2::CENTER_CENTER, t, FontId::proportional(taille * self.k), c);
    }
    pub fn texte_g(&self, x: f32, y: f32, t: &str, taille: f32, c: Color32) {
        self.p.text(self.pt(x, y), Align2::LEFT_CENTER, t, FontId::proportional(taille * self.k), c);
    }
    /// Barre de jauge (0 à 1).
    pub fn jauge(&self, x: f32, y: f32, w: f32, h: f32, v: f32, c: Color32) {
        self.rect(x, y, w, h, Color32::from_black_alpha(140));
        self.rect(x, y, w * v.clamp(0.0, 1.0), h, c);
    }
}

pub fn gris(v: u8) -> Color32 {
    Color32::from_gray(v)
}
pub fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

// ---------------- Petits calculs ----------------

pub fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Distance d'un point à un segment.
pub fn dist_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    dist(p, (a.0 + t * dx, a.1 + t * dy))
}

pub fn dans(x: f32, y: f32, rx: f32, ry: f32, rw: f32, rh: f32) -> bool {
    x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
}

// ---------------- Un jeu ----------------

pub trait Jeu {
    /// Avance le jeu de `dt` secondes.
    fn maj(&mut self, dt: f32, e: &Entree);
    fn dessiner(&self, t: &Toile);
    fn score(&self) -> i64;
    fn fini(&self) -> bool;
    /// Petit texte affiché au-dessus du jeu (vies, temps…).
    fn etat(&self) -> String {
        String::new()
    }
}

/// Fiche d'un jeu du catalogue.
pub struct Def {
    pub nom: &'static str,
    pub aide: &'static str,
    pub creer: fn() -> Box<dyn Jeu>,
}

fn catalogue_casse_tetes() -> Vec<Def> {
    let mut v = crate::casse1::liste();
    v.extend(crate::casse2::liste());
    v.extend(crate::casse3::liste());
    v.extend(crate::casse4::liste());
    v
}

fn catalogue_gestion() -> Vec<Def> {
    let mut v = crate::gestion1::liste();
    v.extend(crate::gestion2::liste());
    v.extend(crate::gestion3::liste());
    v.extend(crate::gestion4::liste());
    v
}

fn catalogue() -> Vec<Def> {
    let mut v = crate::arcade1::liste();
    v.extend(crate::arcade2::liste());
    v.extend(crate::arcade3::liste());
    v.extend(crate::arcade4::liste());
    v
}

// ---------------- L'outil ----------------

pub struct Arcade {
    titre: &'static str,
    cle: &'static str,
    jeux: Vec<Def>,
    choisi: Option<usize>,
    jeu: Option<Box<dyn Jeu>>,
    records: HashMap<String, i64>,
    pause: bool,
    dernier: Instant,
    cherche: String,
    boutons: bool,
    tactile: Manette,
    note: bool,
}

impl Arcade {
    pub fn new() -> Self {
        Self::avec("🕹 Salle d'arcade", "arcade", catalogue())
    }

    /// Les casse-têtes et jeux de réflexion (idées 237 à 282), dans le même cadre.
    pub fn casse_tetes() -> Self {
        Self::avec("🧩 Salle des casse-têtes", "casse_tetes", catalogue_casse_tetes())
    }

    /// Les jeux de simulation et de gestion (idées 283 à 332), dans le même cadre.
    pub fn gestion() -> Self {
        Self::avec("🏗 Salle de gestion", "gestion", catalogue_gestion())
    }

    fn avec(titre: &'static str, cle: &'static str, jeux: Vec<Def>) -> Self {
        let mut a = Arcade {
            titre,
            cle,
            jeux,
            choisi: None,
            jeu: None,
            records: charger(cle),
            pause: false,
            dernier: Instant::now(),
            cherche: String::new(),
            boutons: cfg!(target_os = "android") && cle == "arcade",
            tactile: Manette::default(),
            note: false,
        };
        // pour les captures : OUTILS_ARCADE=<numéro> ouvre directement un jeu
        if let Some(k) = std::env::var(match cle { "arcade" => "OUTILS_ARCADE", "gestion" => "OUTILS_GESTION", _ => "OUTILS_CASSE" }).ok().and_then(|x| x.parse::<usize>().ok()) {
            if k < a.jeux.len() {
                a.lancer(k);
            }
        }
        a
    }

    fn lancer(&mut self, k: usize) {
        self.choisi = Some(k);
        self.jeu = Some((self.jeux[k].creer)());
        self.pause = false;
        self.note = false;
        self.dernier = Instant::now();
    }

    fn noter(&mut self) {
        let (Some(k), Some(j)) = (self.choisi, &self.jeu) else { return };
        let nom = self.jeux[k].nom.to_string();
        let s = j.score();
        if s > *self.records.get(&nom).unwrap_or(&0) {
            self.records.insert(nom, s);
            enregistrer(self.cle, &self.records);
        }
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{} · {} jeux", self.titre, self.jeux.len())).strong().size(18.0));
            ui.add(egui::TextEdit::singleline(&mut self.cherche).hint_text("🔎 chercher un jeu").desired_width(180.0));
            if ui.button("🎲 Au hasard").clicked() {
                let k = hasard(self.jeux.len() as u64) as usize;
                self.lancer(k);
            }
        });
        if self.cle == "arcade" {
            ui.weak("Seul : flèches ou ZQSD et Espace. À deux : ZQSD + Espace contre flèches + Entrée. Records gardés.");
        } else {
            ui.weak("Tout se joue à la souris (ou au doigt), parfois avec le clavier pour écrire. Records gardés.");
        }
        ui.add_space(6.0);
        let cherche = self.cherche.to_lowercase();
        let mut lance = None;
        let lb = ((ui.available_width() - 16.0) / 2.0).min(190.0); // au moins deux jeux par ligne sur un téléphone
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, d) in self.jeux.iter().enumerate() {
                    if !cherche.is_empty() && !d.nom.to_lowercase().contains(&cherche) && !d.aide.to_lowercase().contains(&cherche) {
                        continue;
                    }
                    let rec = self.records.get(d.nom).copied().unwrap_or(0);
                    let texte = if rec > 0 { format!("{}\nrecord {}", d.nom, rec) } else { d.nom.to_string() };
                    if ui.add_sized([lb, 46.0], egui::Button::new(texte).wrap()).on_hover_text(d.aide).clicked() {
                        lance = Some(k);
                    }
                }
            });
        });
        if let Some(k) = lance {
            self.lancer(k);
        }
    }
}

fn manette(i: &egui::InputState, g: &[Key], d: &[Key], h: &[Key], b: &[Key], a: &[Key]) -> Manette {
    let tenu = |ks: &[Key]| ks.iter().any(|k| i.key_down(*k));
    let appui = |ks: &[Key]| ks.iter().any(|k| i.key_pressed(*k));
    Manette { g: tenu(g), d: tenu(d), h: tenu(h), b: tenu(b), a: tenu(a), appui: [appui(g), appui(d), appui(h), appui(b), appui(a)] }
}

const LETTRES: [Key; 17] = [Key::T, Key::A, Key::E, Key::R, Key::F, Key::G, Key::H, Key::J, Key::K, Key::L, Key::M, Key::N, Key::C, Key::V, Key::B, Key::P, Key::O];

impl Outil for Arcade {
    fn nom(&self) -> &'static str {
        self.titre
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let Some(k) = self.choisi else {
            self.menu(ui);
            return;
        };
        let mut retour = false;
        let mut rejouer = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("← Tous les jeux").clicked() {
                retour = true;
            }
            ui.label(RichText::new(self.jeux[k].nom).strong().size(17.0));
            if ui.button("↺ Recommencer").clicked() {
                rejouer = true;
            }
            ui.toggle_value(&mut self.pause, "⏸ Pause");
            ui.checkbox(&mut self.boutons, "Boutons à l'écran");
            if let Some(j) = &self.jeu {
                let rec = self.records.get(self.jeux[k].nom).copied().unwrap_or(0);
                ui.label(format!("Score {} · record {}", j.score(), rec.max(j.score())));
                let e = j.etat();
                if !e.is_empty() {
                    ui.label(RichText::new(e).color(Color32::from_rgb(255, 200, 90)));
                }
            }
        });
        ui.weak(self.jeux[k].aide);
        if retour {
            self.noter();
            self.choisi = None;
            self.jeu = None;
            return;
        }
        if rejouer {
            self.noter();
            self.lancer(k);
        }

        // zone de jeu à l'échelle
        let place = ui.available_size() - Vec2::new(0.0, if self.boutons { 70.0 } else { 6.0 });
        let echelle = (place.x / L).min(place.y / H).clamp(0.4, 2.0);
        let (zone, rep) = ui.allocate_exact_size(Vec2::new(L, H) * echelle, Sense::click_and_drag());
        let mut e = Entree::default();
        ui.input(|i| {
            e.j1 = manette(i, &[Key::Q, Key::A], &[Key::D], &[Key::Z, Key::W], &[Key::S], &[Key::Space]);
            e.j2 = manette(i, &[Key::ArrowLeft], &[Key::ArrowRight], &[Key::ArrowUp], &[Key::ArrowDown], &[Key::Enter]);
            if let Some(p) = i.pointer.latest_pos() {
                if zone.expand(40.0).contains(p) {
                    e.souris = Some(Pos2::new(((p.x - zone.min.x) / echelle).clamp(0.0, L), ((p.y - zone.min.y) / echelle).clamp(0.0, H)));
                }
            }
            let dedans = i.pointer.latest_pos().is_some_and(|p| zone.contains(p));
            e.clic = dedans && i.pointer.primary_pressed();
            e.tenu = i.pointer.primary_down() && (dedans || rep.dragged());
            e.lache = i.pointer.primary_released();
            e.clic_droit = dedans && i.pointer.secondary_pressed();
            for ev in &i.events {
                match ev {
                    egui::Event::Text(t) => e.texte.push_str(t),
                    egui::Event::Key { key: Key::Backspace | Key::Delete, pressed: true, .. } => e.efface = true,
                    _ => {}
                }
            }
            for t in LETTRES {
                if i.key_pressed(t) {
                    e.touches.push(t);
                }
                if i.key_down(t) {
                    e.tenues.push(t);
                }
            }
            if (self.cle == "arcade" && i.key_pressed(Key::P)) || i.key_pressed(Key::Escape) {
                self.pause = !self.pause;
            }
        });
        e.solo = e.j1.ou(e.j2).ou(self.tactile);
        e.j1 = e.j1.ou(self.tactile);

        let dt = self.dernier.elapsed().as_secs_f32().min(0.05);
        self.dernier = Instant::now();
        let mut fini = false;
        if let Some(j) = &mut self.jeu {
            if !self.pause && !j.fini() {
                j.maj(dt, &e);
            }
            fini = j.fini();
            let p = ui.painter_at(zone);
            let t = Toile { p: &p, o: zone.min, k: echelle };
            j.dessiner(&t);
            if fini {
                t.rect(0.0, H / 2.0 - 50.0, L, 100.0, Color32::from_black_alpha(170));
                t.texte(L / 2.0, H / 2.0 - 15.0, &format!("Partie terminée · score {}", j.score()), 30.0, Color32::WHITE);
                t.texte(L / 2.0, H / 2.0 + 22.0, "R ou « Recommencer » pour rejouer", 18.0, gris(200));
            } else if self.pause {
                t.texte(L / 2.0, H / 2.0, "⏸ Pause (P)", 34.0, Color32::WHITE);
            }
        }
        if fini && !self.note {
            self.note = true;
            self.noter();
        }
        if fini && e.appuie(Key::R) {
            self.lancer(k);
        }

        // boutons tactiles
        self.tactile = Manette::default();
        if self.boutons {
            ui.horizontal(|ui| {
                let b = |ui: &mut egui::Ui, txt: &str| {
                    let r = ui.add_sized([60.0, 52.0], egui::Button::new(RichText::new(txt).size(22.0)));
                    (r.is_pointer_button_down_on(), r.drag_started() || r.clicked())
                };
                let (g, ga) = b(ui, "◀");
                let (h, ha) = b(ui, "▲");
                let (bb, ba) = b(ui, "▼");
                let (d, da) = b(ui, "▶");
                ui.add_space(20.0);
                let (a, aa) = b(ui, "●");
                self.tactile = Manette { g, d, h, b: bb, a, appui: [ga, da, ha, ba, aa] };
            });
        }
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque jeu tourne 40 secondes de jeu avec des commandes au hasard, sans planter.
    #[test]
    fn tous_les_jeux_tournent() {
        let ctx = egui::Context::default();
        assert_eq!(catalogue().len(), 49);
        let mut tous = catalogue();
        tous.extend(catalogue_casse_tetes());
        tous.extend(catalogue_gestion());
        for d in tous {
            let mut j = (d.creer)();
            for image in 0..2400 {
                let mut e = Entree::default();
                let m = |k: usize| Manette { g: (image / 30 + k) % 4 == 0, d: (image / 30 + k) % 4 == 1, h: (image / 45 + k) % 3 == 0, b: (image / 45 + k) % 3 == 1, a: image % 20 < 10, appui: [image % 37 == 0, image % 41 == 0, image % 43 == 0, image % 47 == 0, image % 13 == 0] };
                e.j1 = m(0);
                e.j2 = m(1);
                e.solo = m(2);
                e.souris = Some(Pos2::new(rnd() * L, rnd() * H));
                e.clic = image % 17 == 0;
                e.tenu = image % 60 < 40;
                e.lache = image % 60 == 40;
                if image % 50 == 0 {
                    e.touches = vec![Key::T, Key::N, Key::R];
                }
                if !j.fini() {
                    j.maj(1.0 / 60.0, &e);
                }
                if image % 200 == 0 {
                    let _ = ctx.run(Default::default(), |ctx| {
                        let p = Painter::new(ctx.clone(), egui::LayerId::background(), Rect::from_min_size(Pos2::ZERO, Vec2::new(L, H)));
                        j.dessiner(&Toile { p: &p, o: Pos2::ZERO, k: 1.0 });
                    });
                }
                let _ = (j.score(), j.etat());
            }
        }
    }
}
