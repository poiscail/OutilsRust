//! ♞ Problèmes d'échecs du jour : un problème par jour (mat en 1, 2 ou 3), le même pour tout le monde,
//! plus le problème du jour de Lichess quand internet répond. Tout coup qui gagne aussi vite est accepté :
//! Outils cherche lui-même le mat, et joue la meilleure défense entre tes coups.
use crate::minijeux3::{glyphe, nom_case, Coup, Glyphes, Position};
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Vec2};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

/// Problèmes intégrés (FEN, mat en N). Trouvés par ordinateur et vérifiés : mat forcé en N, pas plus vite,
/// et un seul premier coup gagnant.
const PROBLEMES: &str = include_str!("donnees/problemes_echecs.txt");

pub fn lire_fen(fen: &str) -> Option<Position> {
    let mut it = fen.split_whitespace();
    let rangs = it.next()?;
    let mut p = [0i8; 64];
    let mut s = 0usize;
    for c in rangs.chars() {
        match c {
            '/' => continue,
            '1'..='8' => s += c as usize - '0' as usize,
            _ => {
                let v = match c.to_ascii_lowercase() {
                    'p' => 1,
                    'n' => 2,
                    'b' => 3,
                    'r' => 4,
                    'q' => 5,
                    'k' => 6,
                    _ => return None,
                };
                if s >= 64 {
                    return None;
                }
                p[s] = if c.is_ascii_uppercase() { v } else { -v };
                s += 1;
            }
        }
    }
    if s != 64 {
        return None;
    }
    let trait_ = if it.next().unwrap_or("w") == "b" { -1 } else { 1 };
    let r = it.next().unwrap_or("-");
    let roques = [r.contains('K'), r.contains('Q'), r.contains('k'), r.contains('q')];
    let ep = it.next().filter(|e| e.len() == 2).and_then(|e| {
        let b = e.as_bytes();
        let (c, l) = ((b[0] as i32 - 'a' as i32), (b[1] as i32 - '1' as i32));
        ((0..8).contains(&c) && (0..8).contains(&l)).then(|| ((7 - l) * 8 + c) as usize)
    });
    Some(Position { p, trait_, roques, ep })
}

pub fn case_depuis(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    if b.len() < 2 {
        return None;
    }
    let (c, l) = (b[0] as i32 - 'a' as i32, b[1] as i32 - '1' as i32);
    ((0..8).contains(&c) && (0..8).contains(&l)).then(|| ((7 - l) * 8 + c) as usize)
}

/// Coup au format « e2e4 » / « e7e8q ».
pub fn coup_uci(p: &Position, u: &str) -> Option<Coup> {
    let (de, vers) = (case_depuis(u.get(0..2)?)?, case_depuis(u.get(2..4)?)?);
    let promo = match u.get(4..5) {
        Some("n") => 2,
        Some("b") => 3,
        Some("r") => 4,
        Some("q") => 5,
        _ => 0,
    };
    p.coups().into_iter().find(|m| m.de == de && m.vers == vers && (m.promo.abs() == promo || (promo == 0 && m.promo.abs() == 5)))
}

/// Notation algébrique (sans + ni #), pour lire les parties de Lichess.
pub fn san(p: &Position, m: Coup) -> String {
    let x = p.p[m.de].abs();
    if x == 6 && m.de.abs_diff(m.vers) == 2 {
        return if m.vers > m.de { "O-O".into() } else { "O-O-O".into() };
    }
    let prise = p.p[m.vers] != 0 || (x == 1 && Some(m.vers) == p.ep);
    let mut s = String::new();
    if x == 1 {
        if prise {
            s.push((b'a' + (m.de % 8) as u8) as char);
        }
    } else {
        s.push(['P', 'N', 'B', 'R', 'Q', 'K'][x as usize - 1]);
        // ambiguïté : une autre pièce pareille peut aller sur la même case
        let autres: Vec<Coup> = p.coups().into_iter().filter(|o| o.vers == m.vers && o.de != m.de && p.p[o.de] == p.p[m.de]).collect();
        if !autres.is_empty() {
            if autres.iter().all(|o| o.de % 8 != m.de % 8) {
                s.push((b'a' + (m.de % 8) as u8) as char);
            } else if autres.iter().all(|o| o.de / 8 != m.de / 8) {
                s.push((b'0' + (8 - m.de / 8) as u8) as char);
            } else {
                s.push_str(&nom_case(m.de));
            }
        }
    }
    if prise {
        s.push('x');
    }
    s.push_str(&nom_case(m.vers));
    if m.promo != 0 {
        s.push('=');
        s.push(['P', 'N', 'B', 'R', 'Q', 'K'][m.promo.unsigned_abs() as usize - 1]);
    }
    s
}

pub fn jouer_san(p: &Position, t: &str) -> Option<Position> {
    let t = t.trim_end_matches(['+', '#', '!', '?']).replace("0-0-0", "O-O-O").replace("0-0", "O-O");
    p.coups().into_iter().find(|m| san(p, *m) == t).map(|m| p.jouer(m))
}

/// Le camp au trait peut-il mater en `n` coups au plus ?
pub fn mat_en(p: &Position, n: u32) -> bool {
    if n == 0 {
        return false;
    }
    for m in p.coups() {
        let q = p.jouer(m);
        let rep = q.coups();
        if rep.is_empty() {
            if q.en_echec(q.trait_) {
                return true;
            }
            continue;
        }
        if n > 1 && rep.iter().all(|r| mat_en(&q.jouer(*r), n - 1)) {
            return true;
        }
    }
    false
}

/// Coups qui matent en `n` au plus (tous ceux qui gagnent aussi vite sont acceptés).
pub fn coups_gagnants(p: &Position, n: u32) -> Vec<Coup> {
    p.coups().into_iter().filter(|m| {
        let q = p.jouer(*m);
        let rep = q.coups();
        if rep.is_empty() {
            return q.en_echec(q.trait_);
        }
        n > 1 && rep.iter().all(|r| mat_en(&q.jouer(*r), n - 1))
    }).collect()
}

/// Meilleure défense : la réponse qui retarde le plus le mat (ou l'évite).
pub fn defense(p: &Position, n: u32) -> Option<Coup> {
    let rep = p.coups();
    let mut meilleur: Option<(u32, Coup)> = None;
    for r in rep {
        let q = p.jouer(r);
        let k = (1..=n).find(|k| mat_en(&q, *k)).unwrap_or(n + 1);
        if meilleur.map_or(true, |(b, _)| k > b) {
            meilleur = Some((k, r));
        }
    }
    meilleur.map(|x| x.1)
}

#[derive(Clone)]
pub struct Probleme {
    pub fen: String,
    pub n: u32,
    pub source: String,
    /// solution Lichess (coups UCI), quand le problème vient de Lichess
    pub solution: Vec<String>,
}

pub fn integres() -> Vec<Probleme> {
    PROBLEMES.lines().filter_map(|l| {
        let (fen, n) = l.rsplit_once(';')?;
        Some(Probleme { fen: fen.trim().into(), n: n.trim().parse().ok()?, source: "Outils".into(), solution: vec![] })
    }).collect()
}

/// Problème du jour : le même pour tout le monde le même jour (difficulté qui monte dans la semaine).
pub fn du_jour(jour: i64) -> Probleme {
    let v = integres();
    let semaine = jour.rem_euclid(7); // 0 = jeudi
    let voulu = match semaine {
        0 | 1 => 1,
        2 | 3 | 4 => 2,
        _ => 3,
    };
    let mut l: Vec<&Probleme> = v.iter().filter(|p| p.n == voulu).collect();
    if l.is_empty() {
        l = v.iter().collect();
    }
    let k = ((jour as u64).wrapping_mul(2654435761) % l.len() as u64) as usize;
    l[k].clone()
}

/// Lit le problème du jour de Lichess (partie + solution).
pub fn lire_lichess(j: &serde_json::Value) -> Option<(Position, Vec<String>, u64)> {
    let pgn = j["game"]["pgn"].as_str()?;
    let mut p = Position::default();
    for t in pgn.split_whitespace() {
        if t.ends_with('.') || t.contains("...") || t.chars().next().is_some_and(|c| c.is_ascii_digit() && t.contains('.')) {
            continue;
        }
        p = jouer_san(&p, t)?;
    }
    let sol: Vec<String> = j["puzzle"]["solution"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
    Some((p, sol, j["puzzle"]["rating"].as_u64().unwrap_or(0)))
}

fn vers_fen(p: &Position) -> String {
    let mut s = String::new();
    for l in 0..8 {
        let mut vide = 0;
        for c in 0..8 {
            let x = p.p[l * 8 + c];
            if x == 0 {
                vide += 1;
                continue;
            }
            if vide > 0 {
                s.push_str(&vide.to_string());
                vide = 0;
            }
            let ch = ['p', 'n', 'b', 'r', 'q', 'k'][x.unsigned_abs() as usize - 1];
            s.push(if x > 0 { ch.to_ascii_uppercase() } else { ch });
        }
        if vide > 0 {
            s.push_str(&vide.to_string());
        }
        if l < 7 {
            s.push('/');
        }
    }
    s.push_str(if p.trait_ == 1 { " w - - 0 1" } else { " b - - 0 1" });
    s
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Etat {
    jour: i64,
    reussi_jour: bool,
    reussis: u32,
    essais: u32,
    serie: u32,
    dernier_reussi: i64,
}

#[derive(PartialEq)]
enum Fin {
    Non,
    Gagne,
    Rate(String),
}

pub struct ProblemesEchecs {
    e: Etat,
    pb: Probleme,
    depart: Position,
    pos: Position,
    moi: i8,
    restant: u32,
    choisie: Option<usize>,
    dernier: Option<Coup>,
    fin: Fin,
    erreurs: u32,
    glyphes: Glyphes,
    lichess: Arc<Mutex<Option<Result<(Position, Vec<String>, u64), String>>>>,
    du_lichess: bool,
    entrainement: usize,
    attente: Option<std::time::Instant>,
    indice: bool,
}

impl ProblemesEchecs {
    pub fn new() -> Self {
        let j = crate::minijeux4::jour_local();
        let pb = du_jour(j);
        let mut e: Etat = charger("echecs_problemes");
        if e.jour != j {
            e.jour = j;
            e.reussi_jour = false;
        }
        let mut s = ProblemesEchecs { e, pb: pb.clone(), depart: Position::default(), pos: Position::default(), moi: 1, restant: 1, choisie: None, dernier: None, fin: Fin::Non, erreurs: 0, glyphes: Glyphes::default(), lichess: Arc::default(), du_lichess: false, entrainement: 0, attente: None, indice: false };
        s.charger_pb(pb);
        s
    }

    fn charger_pb(&mut self, pb: Probleme) {
        let p = lire_fen(&pb.fen).unwrap_or_default();
        self.depart = p;
        self.pos = p;
        self.moi = p.trait_;
        self.restant = pb.n;
        self.pb = pb;
        self.choisie = None;
        self.dernier = None;
        self.fin = Fin::Non;
        self.erreurs = 0;
        self.attente = None;
        self.indice = false;
    }

    fn recommencer(&mut self) {
        let pb = self.pb.clone();
        let err = self.erreurs;
        self.charger_pb(pb);
        self.erreurs = err;
    }

    fn charger_lichess(&self) {
        let r = self.lichess.clone();
        *r.lock().unwrap() = None;
        std::thread::spawn(move || {
            let v = ureq::get("https://lichess.org/api/puzzle/daily").timeout(Duration::from_secs(15)).call().map_err(|e| e.to_string()).and_then(|r| r.into_json::<serde_json::Value>().map_err(|e| e.to_string()));
            let res = v.and_then(|j| lire_lichess(&j).ok_or_else(|| "problème illisible".to_string()));
            *r.lock().unwrap() = Some(res);
        });
    }

    fn reussi(&mut self) {
        self.fin = Fin::Gagne;
        self.e.essais += 1;
        if self.erreurs == 0 {
            self.e.reussis += 1;
        }
        let j = crate::minijeux4::jour_local();
        if !self.du_lichess && self.entrainement == 0 && !self.e.reussi_jour {
            self.e.reussi_jour = true;
            self.e.serie = if self.e.dernier_reussi == j - 1 { self.e.serie + 1 } else { 1 };
            self.e.dernier_reussi = j;
        }
        enregistrer("echecs_problemes", &self.e);
    }

    /// Coup du joueur : est-il gagnant ?
    fn jouer_moi(&mut self, m: Coup) {
        let bon = if !self.pb.solution.is_empty() {
            // Lichess : la solution, ou tout mat immédiat
            let fait = (self.pb.n - self.restant) as usize * 2;
            let attendu = self.pb.solution.get(fait).cloned().unwrap_or_default();
            let q = self.pos.jouer(m);
            coup_uci(&self.pos, &attendu) == Some(m) || (q.coups().is_empty() && q.en_echec(q.trait_))
        } else {
            coups_gagnants(&self.pos, self.restant).contains(&m)
        };
        if !bon {
            self.erreurs += 1;
            self.e.essais += 1;
            enregistrer("echecs_problemes", &self.e);
            self.fin = Fin::Rate(format!("{} ne gagne pas assez vite. Réessaie !", san(&self.pos, m)));
            return;
        }
        self.pos = self.pos.jouer(m);
        self.dernier = Some(m);
        if self.pos.coups().is_empty() && self.pos.en_echec(self.pos.trait_) {
            self.reussi();
            return;
        }
        self.restant = self.restant.saturating_sub(1);
        if self.restant == 0 {
            // problème Lichess sans mat : la solution est jouée en entier
            self.reussi();
            return;
        }
        self.attente = Some(std::time::Instant::now());
    }

    fn reponse(&mut self) {
        let r = if !self.pb.solution.is_empty() {
            let fait = (self.pb.n - self.restant) as usize * 2 - 1;
            self.pb.solution.get(fait).and_then(|u| coup_uci(&self.pos, u))
        } else {
            defense(&self.pos, self.restant)
        };
        match r {
            Some(r) => {
                self.pos = self.pos.jouer(r);
                self.dernier = Some(r);
            }
            None => self.reussi(),
        }
    }
}

impl Outil for ProblemesEchecs {
    fn nom(&self) -> &'static str {
        "♞ Problèmes d'échecs du jour"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        (!self.e.reussi_jour).then(|| "Le problème d'échecs du jour t'attend".into())
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if let Some(t) = self.attente {
            if t.elapsed() > Duration::from_millis(500) {
                self.attente = None;
                self.reponse();
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
        }
        let lich = self.lichess.lock().unwrap().take();
        if let Some(r) = lich {
            match r {
                Ok((p, sol, note)) => {
                    let n = sol.len().div_ceil(2) as u32;
                    let pb = Probleme { fen: vers_fen(&p), n, source: format!("Lichess (niveau {note})"), solution: sol };
                    self.charger_pb(pb);
                    self.depart.roques = p.roques;
                    self.pos = self.depart;
                    self.du_lichess = true;
                }
                Err(e) => self.fin = Fin::Rate(format!("Lichess ne répond pas ({e}).")),
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(!self.du_lichess && self.entrainement == 0, RichText::new("📅 Problème du jour").size(16.0)).clicked() {
                self.du_lichess = false;
                self.entrainement = 0;
                self.charger_pb(du_jour(crate::minijeux4::jour_local()));
            }
            if ui.selectable_label(self.du_lichess, RichText::new("🌐 Problème du jour de Lichess").size(16.0)).clicked() {
                self.charger_lichess();
            }
            if ui.selectable_label(self.entrainement > 0, RichText::new("🎲 Entraînement").size(16.0)).clicked() || (self.entrainement > 0 && self.fin == Fin::Gagne && ui.button("Suivant ▶").clicked()) {
                let v = integres();
                self.entrainement = 1 + crate::outil::hasard(v.len() as u64) as usize;
                self.du_lichess = false;
                self.charger_pb(v[self.entrainement - 1].clone());
            }
        });
        ui.horizontal_wrapped(|ui| {
            let camp = if self.moi == 1 { "Les blancs" } else { "Les noirs" };
            let t = if self.pb.solution.is_empty() { format!("{camp} jouent et matent en {}", self.pb.n) } else { format!("{camp} jouent : trouve la meilleure suite ({} coup(s))", self.pb.n) };
            ui.label(RichText::new(t).size(20.0).strong().color(OR));
            ui.weak(format!("· {}", self.pb.source));
        });
        ui.weak(format!("🔥 série : {} jour(s) · réussis du premier coup : {} sur {}", self.e.serie, self.e.reussis, self.e.essais));
        match &self.fin {
            Fin::Gagne => {
                ui.label(RichText::new(if self.erreurs == 0 { "🎉 Échec et mat ! Trouvé du premier coup." } else { "✅ Échec et mat ! Bravo." }).size(18.0).color(VERT));
            }
            Fin::Rate(t) => {
                let t = t.clone();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("❌ {t}")).color(ROSE));
                    if ui.button("↺ Recommencer").clicked() {
                        self.recommencer();
                    }
                });
            }
            Fin::Non => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(if self.pos.trait_ == self.moi { "À toi : clique une pièce puis sa case d'arrivée." } else { "L'adversaire répond…" });
                    if ui.button("💡 Indice").clicked() {
                        self.indice = true;
                    }
                });
            }
        }
        let gagnants: Vec<Coup> = if self.indice && self.fin == Fin::Non && self.pos.trait_ == self.moi {
            if self.pb.solution.is_empty() {
                coups_gagnants(&self.pos, self.restant)
            } else {
                let fait = (self.pb.n - self.restant) as usize * 2;
                self.pb.solution.get(fait).and_then(|u| coup_uci(&self.pos, u)).into_iter().collect()
            }
        } else {
            vec![]
        };
        // échiquier
        let c = ((ui.available_height() - 20.0).min(ui.available_width()) / 8.0).clamp(34.0, 70.0);
        let (zone, _) = ui.allocate_exact_size(Vec2::splat(c * 8.0), Sense::hover());
        let coups = self.pos.coups();
        let cibles: Vec<usize> = self.choisie.map(|s| coups.iter().filter(|m| m.de == s).map(|m| m.vers).collect()).unwrap_or_default();
        let blancs = self.moi == 1;
        let mut clic = None;
        for v in 0..64 {
            let s = if blancs { v } else { 63 - v };
            let r = Rect::from_min_size(zone.min + Vec2::new((v % 8) as f32 * c, (v / 8) as f32 * c), Vec2::splat(c));
            let clair = (s / 8 + s % 8) % 2 == 0;
            let mut fond = if clair { Color32::from_rgb(238, 226, 200) } else { Color32::from_rgb(120, 150, 100) };
            if self.dernier.is_some_and(|m| m.de == s || m.vers == s) {
                fond = fond.lerp_to_gamma(OR, 0.45);
            }
            if self.choisie == Some(s) {
                fond = fond.lerp_to_gamma(ROSE, 0.6);
            }
            if gagnants.iter().any(|m| m.de == s) {
                fond = fond.lerp_to_gamma(Color32::from_rgb(80, 160, 255), 0.5);
            }
            if self.pos.p[s].abs() == 6 && self.pos.p[s].signum() == self.pos.trait_ && self.pos.en_echec(self.pos.trait_) {
                fond = Color32::from_rgb(220, 60, 60);
            }
            ui.painter().rect_filled(r, 0.0, fond);
            let x = self.pos.p[s];
            if x != 0 {
                let (col, cont) = if x > 0 { ([255, 255, 255], [40, 30, 40]) } else { ([30, 25, 35], [230, 220, 230]) };
                self.glyphes.dessiner(ui, r.shrink(c * 0.08), glyphe(x), col, Some(cont));
            }
            if cibles.contains(&s) {
                ui.painter().circle_filled(r.center(), c * 0.14, Color32::from_black_alpha(90));
            }
            if v % 8 == 0 {
                ui.painter().text(r.left_top() + Vec2::new(2.0, 1.0), Align2::LEFT_TOP, (8 - s / 8).to_string(), FontId::proportional(10.0), Color32::from_gray(70));
            }
            if v >= 56 {
                ui.painter().text(r.right_bottom() - Vec2::new(2.0, 1.0), Align2::RIGHT_BOTTOM, ((b'a' + (s % 8) as u8) as char).to_string(), FontId::proportional(10.0), Color32::from_gray(70));
            }
            if ui.interact(r, ui.id().with(("probleme", v)), Sense::click()).clicked() {
                clic = Some(s);
            }
        }
        if let Some(s) = clic {
            if self.fin == Fin::Non && self.pos.trait_ == self.moi && self.attente.is_none() {
                if cibles.contains(&s) {
                    let de = self.choisie.unwrap();
                    let m = coups.iter().find(|m| m.de == de && m.vers == s && (m.promo == 0 || m.promo.abs() == 5)).copied().unwrap();
                    self.choisie = None;
                    self.indice = false;
                    self.jouer_moi(m);
                } else if self.pos.p[s] != 0 && self.pos.p[s].signum() == self.moi {
                    self.choisie = Some(s);
                } else {
                    self.choisie = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fen_et_san() {
        let p = lire_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(p, Position::default());
        let q = jouer_san(&p, "e4").and_then(|q| jouer_san(&q, "e5")).and_then(|q| jouer_san(&q, "Nf3")).unwrap();
        assert_eq!(q.p[case_depuis("f3").unwrap()], 2);
        assert!(lire_fen(&vers_fen(&q)).is_some());
    }

    #[test]
    fn mat_du_berger() {
        // les blancs matent en 1 : Dxf7#
        let p = lire_fen("r1bqkbnr/pppp1ppp/2n5/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 0 1").unwrap();
        let g = coups_gagnants(&p, 1);
        assert_eq!(g.len(), 1);
        assert_eq!(san(&p, g[0]), "Qxf7");
    }

    #[test]
    fn problemes_integres() {
        let v = integres();
        assert!(v.len() >= 30, "{}", v.len());
        // quelques-uns vérifiés en entier (les mat en 3 sont plus longs)
        for pb in v.iter().filter(|p| p.n <= 2).take(12) {
            let p = lire_fen(&pb.fen).unwrap();
            assert!(!coups_gagnants(&p, pb.n).is_empty(), "{}", pb.fen);
            if pb.n > 1 {
                assert!(!mat_en(&p, pb.n - 1), "{}", pb.fen);
            }
        }
        let d = du_jour(20_000);
        assert!(lire_fen(&d.fen).is_some());
    }

    #[test]
    fn lichess() {
        let j = serde_json::json!({"game": {"pgn": "e4 e5 Bc4 Nc6 Qh5 Nf6"}, "puzzle": {"solution": ["h5f7"], "rating": 600}});
        let (p, sol, _) = lire_lichess(&j).unwrap();
        assert_eq!(coup_uci(&p, &sol[0]).map(|m| san(&p, m)), Some("Qxf7".into()));
    }
}
