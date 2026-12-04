//! 🖍 Tableau blanc partagé : dessiner à plusieurs, chacun sur son PC (ou téléphone) de la maison.
//! Les traits partent en diffusion UDP sur le réseau local : tous ceux qui ont ouvert le même tableau
//! les reçoivent. Un nouvel arrivant demande les traits déjà faits.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, Pos2, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const PORT: u16 = 47_823;
const ROSE: Color32 = Color32::from_rgb(255, 95, 162);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Trait {
    pub id: u64,
    pub auteur: String,
    pub couleur: [u8; 3],
    pub epaisseur: f32,
    /// points en coordonnées du tableau (0..1600 × 0..1000)
    pub points: Vec<[f32; 2]>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "t")]
pub enum Message {
    /// un trait (ou un morceau d'un trait en cours : même id, points ajoutés)
    Trait { tableau: String, trait_: Trait },
    Effacer { tableau: String, id: u64 },
    ToutEffacer { tableau: String },
    /// « je suis là » (toutes les 3 s) ; `demande` : envoyez-moi ce qui est déjà dessiné
    Present { tableau: String, nom: String, couleur: [u8; 3], demande: bool },
}

impl Message {
    pub fn tableau(&self) -> &str {
        match self {
            Message::Trait { tableau, .. } | Message::Effacer { tableau, .. } | Message::ToutEffacer { tableau } | Message::Present { tableau, .. } => tableau,
        }
    }
}

/// Découpe un trait trop long en paquets UDP raisonnables (≤ 300 points chacun).
pub fn paquets(tableau: &str, t: &Trait) -> Vec<String> {
    let mut v = vec![];
    for morceau in t.points.chunks(300) {
        let m = Message::Trait { tableau: tableau.to_string(), trait_: Trait { points: morceau.to_vec(), ..t.clone() } };
        if let Ok(s) = serde_json::to_string(&m) {
            v.push(s);
        }
    }
    v
}

/// Ajoute un trait reçu : complète celui qui a le même id, sinon le crée.
pub fn recevoir(traits: &mut Vec<Trait>, t: Trait) {
    match traits.iter_mut().find(|x| x.id == t.id) {
        Some(x) => {
            for p in t.points {
                if !x.points.contains(&p) {
                    x.points.push(p);
                }
            }
        }
        None => traits.push(t),
    }
}

pub const LT: f32 = 1600.0;
pub const HT: f32 = 1000.0;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Reglages {
    nom: String,
    tableau: String,
    couleur: [u8; 3],
    epaisseur: f32,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages { nom: String::new(), tableau: "maison".into(), couleur: [30, 30, 30], epaisseur: 4.0 }
    }
}

pub struct TableauBlanc {
    r: Reglages,
    traits: Vec<Trait>,
    en_cours: Option<Trait>,
    envoye: usize,
    socket: Option<Arc<UdpSocket>>,
    recus: Arc<Mutex<Vec<Message>>>,
    presents: Vec<(String, [u8; 3], Instant)>,
    dernier_signe: Option<Instant>,
    gomme: bool,
    erreur: String,
    connecte: bool,
}

const COULEURS: [[u8; 3]; 9] = [[30, 30, 30], [230, 60, 60], [255, 140, 0], [240, 200, 40], [60, 170, 80], [50, 120, 230], [140, 70, 200], [255, 95, 162], [255, 255, 255]];

impl TableauBlanc {
    pub fn new() -> Self {
        let mut r: Reglages = charger("tableau_blanc");
        if r.nom.is_empty() {
            r.nom = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| format!("Invité {}", hasard(100)));
        }
        TableauBlanc { r, traits: vec![], en_cours: None, envoye: 0, socket: None, recus: Arc::default(), presents: vec![], dernier_signe: None, gomme: false, erreur: String::new(), connecte: false }
    }

    fn connecter(&mut self) {
        match UdpSocket::bind(("0.0.0.0", PORT)) {
            Ok(s) => {
                let _ = s.set_broadcast(true);
                let s = Arc::new(s);
                let lecture = s.clone();
                let recus = self.recus.clone();
                std::thread::spawn(move || {
                    let mut buf = vec![0u8; 65_000];
                    while let Ok((n, _)) = lecture.recv_from(&mut buf) {
                        if let Ok(m) = serde_json::from_slice::<Message>(&buf[..n]) {
                            if let Ok(mut v) = recus.lock() {
                                v.push(m);
                            }
                        }
                    }
                });
                self.socket = Some(s);
                self.connecte = true;
                self.erreur.clear();
                self.signe(true);
            }
            Err(e) => self.erreur = format!("Réseau indisponible ({e}). Un autre tableau blanc est peut-être déjà ouvert sur ce PC."),
        }
    }

    fn envoyer(&self, s: &str) {
        if let Some(sock) = &self.socket {
            let _ = sock.send_to(s.as_bytes(), ("255.255.255.255", PORT));
        }
    }

    fn envoyer_msg(&self, m: &Message) {
        if let Ok(s) = serde_json::to_string(m) {
            self.envoyer(&s);
        }
    }

    fn signe(&mut self, demande: bool) {
        self.dernier_signe = Some(Instant::now());
        self.envoyer_msg(&Message::Present { tableau: self.r.tableau.clone(), nom: self.r.nom.clone(), couleur: self.r.couleur, demande });
    }

    fn traiter(&mut self) {
        let msgs: Vec<Message> = self.recus.lock().map(|mut v| v.drain(..).collect()).unwrap_or_default();
        for m in msgs {
            if m.tableau() != self.r.tableau {
                continue;
            }
            match m {
                Message::Trait { trait_, .. } => recevoir(&mut self.traits, trait_),
                Message::Effacer { id, .. } => self.traits.retain(|t| t.id != id),
                Message::ToutEffacer { .. } => self.traits.clear(),
                Message::Present { nom, couleur, demande, .. } => {
                    if nom != self.r.nom {
                        match self.presents.iter_mut().find(|p| p.0 == nom) {
                            Some(p) => {
                                p.1 = couleur;
                                p.2 = Instant::now();
                            }
                            None => self.presents.push((nom, couleur, Instant::now())),
                        }
                        if demande {
                            // le nouveau venu reçoit mes traits
                            for t in self.traits.iter().filter(|t| t.auteur == self.r.nom) {
                                for p in paquets(&self.r.tableau, t) {
                                    self.envoyer(&p);
                                }
                            }
                        }
                    }
                }
            }
        }
        self.presents.retain(|p| p.2.elapsed() < Duration::from_secs(10));
    }

    fn image(&self) -> image::RgbaImage {
        let mut img = image::RgbaImage::from_pixel(LT as u32, HT as u32, image::Rgba([255, 255, 255, 255]));
        for t in &self.traits {
            let c = [t.couleur[0], t.couleur[1], t.couleur[2], 255];
            for w in t.points.windows(2) {
                let (a, b) = (w[0], w[1]);
                let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 1.5).ceil().max(1.0) as usize;
                for k in 0..=n {
                    let f = k as f32 / n as f32;
                    crate::creatif5::disque(&mut img, a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, t.epaisseur / 2.0, c, false);
                }
            }
            if t.points.len() == 1 {
                crate::creatif5::disque(&mut img, t.points[0][0], t.points[0][1], t.epaisseur / 2.0, c, false);
            }
        }
        img
    }
}

impl Outil for TableauBlanc {
    fn nom(&self) -> &'static str {
        "🖍 Tableau blanc partagé"
    }
    fn cat(&self) -> Cat {
        Cat::Creatif
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if !self.connecte && self.erreur.is_empty() {
            self.connecter();
        }
        self.traiter();
        if self.dernier_signe.is_some_and(|d| d.elapsed() > Duration::from_secs(3)) {
            self.signe(false);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(60));
        ui.horizontal_wrapped(|ui| {
            ui.label("Moi :");
            if ui.add(egui::TextEdit::singleline(&mut self.r.nom).desired_width(100.0)).lost_focus() {
                enregistrer("tableau_blanc", &self.r);
            }
            ui.label("Tableau :");
            let r = ui.add(egui::TextEdit::singleline(&mut self.r.tableau).desired_width(100.0)).on_hover_text("Ceux qui ouvrent le même nom de tableau dessinent ensemble");
            if r.lost_focus() {
                self.traits.clear();
                enregistrer("tableau_blanc", &self.r);
                self.signe(true);
            }
            ui.separator();
            if self.presents.is_empty() {
                ui.weak("👤 seul pour l'instant : ouvre ce tableau sur un autre PC de la maison");
            } else {
                ui.label(format!("👥 {} :", self.presents.len() + 1));
                for (n, c, _) in &self.presents {
                    ui.label(RichText::new(n).color(Color32::from_rgb(c[0], c[1], c[2])).strong());
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for c in COULEURS {
                let col = Color32::from_rgb(c[0], c[1], c[2]);
                let (r, p) = ui.allocate_painter(Vec2::splat(26.0), Sense::click());
                p.circle_filled(r.rect.center(), 11.0, col);
                if self.r.couleur == c && !self.gomme {
                    p.circle_stroke(r.rect.center(), 13.0, Stroke::new(2.0f32, ROSE));
                }
                if r.clicked() {
                    self.r.couleur = c;
                    self.gomme = false;
                }
            }
            if ui.available_size_before_wrap().x < 260.0 {
                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
            }
            ui.add(egui::Slider::new(&mut self.r.epaisseur, 1.0..=30.0).text("épaisseur"));
            ui.toggle_value(&mut self.gomme, "🧽 Gomme (efface un trait)");
            if ui.button("↶ Annuler mon dernier trait").clicked() {
                if let Some(k) = self.traits.iter().rposition(|t| t.auteur == self.r.nom) {
                    let id = self.traits.remove(k).id;
                    self.envoyer_msg(&Message::Effacer { tableau: self.r.tableau.clone(), id });
                }
            }
            if ui.button("🗑 Tout effacer (pour tous)").clicked() {
                self.traits.clear();
                self.envoyer_msg(&Message::ToutEffacer { tableau: self.r.tableau.clone() });
            }
            if ui.button("💾 Enregistrer l'image").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("tableau.png").save_file() {
                    if let Err(e) = self.image().save(p) {
                        self.erreur = e.to_string();
                    }
                }
            }
        });
        if !self.erreur.is_empty() {
            ui.horizontal(|ui| {
                ui.colored_label(ROSE, &self.erreur);
                if ui.button("Réessayer").clicked() {
                    self.erreur.clear();
                }
            });
        }
        // le tableau garde ses proportions
        let dispo = ui.available_size();
        let e = (dispo.x / LT).min((dispo.y - 4.0) / HT).max(0.2);
        let (r, p) = ui.allocate_painter(Vec2::new(LT * e, HT * e), Sense::click_and_drag());
        let o = r.rect.min;
        p.rect_filled(r.rect, 6.0, Color32::WHITE);
        let ecran = |q: [f32; 2]| o + Vec2::new(q[0], q[1]) * e;
        let dessiner = |t: &Trait| {
            let col = Color32::from_rgb(t.couleur[0], t.couleur[1], t.couleur[2]);
            if t.points.len() == 1 {
                p.circle_filled(ecran(t.points[0]), t.epaisseur * e / 2.0, col);
            } else {
                p.add(Shape::line(t.points.iter().map(|q| ecran(*q)).collect(), Stroke::new(t.epaisseur * e, col)));
            }
        };
        for t in &self.traits {
            dessiner(t);
        }
        if let Some(t) = &self.en_cours {
            dessiner(t);
        }
        let souris = r.interact_pointer_pos().map(|m| [((m.x - o.x) / e).clamp(0.0, LT), ((m.y - o.y) / e).clamp(0.0, HT)]);
        if self.gomme {
            if let (true, Some(m)) = (r.clicked() || r.dragged(), souris) {
                let proche = self.traits.iter().position(|t| t.points.iter().any(|q| (q[0] - m[0]).hypot(q[1] - m[1]) < 12.0 + t.epaisseur));
                if let Some(k) = proche {
                    let id = self.traits.remove(k).id;
                    self.envoyer_msg(&Message::Effacer { tableau: self.r.tableau.clone(), id });
                }
            }
            if let Some(h) = r.hover_pos() {
                p.circle_stroke(h, 12.0 * e.max(0.5), Stroke::new(1.0f32, Color32::GRAY));
            }
        } else {
            if r.drag_started() || (r.clicked() && self.en_cours.is_none()) {
                if let Some(m) = souris {
                    self.en_cours = Some(Trait { id: hasard(u64::MAX), auteur: self.r.nom.clone(), couleur: self.r.couleur, epaisseur: self.r.epaisseur, points: vec![m] });
                    self.envoye = 0;
                }
            }
            if r.dragged() {
                if let (Some(t), Some(m)) = (&mut self.en_cours, souris) {
                    if t.points.last().is_none_or(|l| (l[0] - m[0]).hypot(l[1] - m[1]) > 1.5) {
                        t.points.push(m);
                    }
                }
                // envoi au fil de l'eau (tous les 20 points)
                if let Some(t) = &self.en_cours {
                    if t.points.len() - self.envoye >= 20 {
                        let morceau = Trait { points: t.points[self.envoye.saturating_sub(1)..].to_vec(), ..t.clone() };
                        for s in paquets(&self.r.tableau, &morceau) {
                            self.envoyer(&s);
                        }
                        self.envoye = t.points.len();
                    }
                }
            }
            if r.drag_stopped() || r.clicked() {
                if let Some(t) = self.en_cours.take() {
                    let morceau = Trait { points: t.points[self.envoye.saturating_sub(1).min(t.points.len() - 1)..].to_vec(), ..t.clone() };
                    for s in paquets(&self.r.tableau, &morceau) {
                        self.envoyer(&s);
                    }
                    self.traits.push(t);
                    enregistrer("tableau_blanc", &self.r);
                }
            }
        }
        let _ = Pos2::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let t = Trait { id: 7, auteur: "Léa".into(), couleur: [1, 2, 3], epaisseur: 4.0, points: (0..650).map(|k| [k as f32, 1.0]).collect() };
        let p = paquets("maison", &t);
        assert_eq!(p.len(), 3);
        let mut tous = vec![];
        for s in &p {
            let m: Message = serde_json::from_str(s).unwrap();
            assert_eq!(m.tableau(), "maison");
            if let Message::Trait { trait_, .. } = m {
                recevoir(&mut tous, trait_);
            }
        }
        assert_eq!(tous.len(), 1);
        assert_eq!(tous[0].points.len(), 650);
        assert!(p.iter().all(|s| s.len() < 60_000));
    }

    #[test]
    fn image_du_tableau() {
        let mut tb = TableauBlanc::new();
        tb.traits.push(Trait { id: 1, auteur: "a".into(), couleur: [255, 0, 0], epaisseur: 10.0, points: vec![[100.0, 100.0], [300.0, 100.0]] });
        let img = tb.image();
        assert_eq!(img.get_pixel(200, 100).0[..3], [255, 0, 0]);
        assert_eq!(img.get_pixel(200, 300).0[..3], [255, 255, 255]);
    }
}
