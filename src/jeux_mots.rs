//! Jeux de chiffres et de lettres :
//! * 🔢 Le compte est bon et 🔤 le mot le plus long (dans le même outil, comme à la télé) ;
//! * 🔀 Anagrammes du jour : les mêmes mots pour tout le monde le même jour.
//!
//! Dictionnaire : ~180 000 mots français sans accents (liste « an-array-of-french-words », licence MIT),
//! rangés en « codage par préfixe » (chiffre = lettres communes avec le mot d'avant) pour rester petit.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::Instant;

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);
const OR: Color32 = Color32::from_rgb(250, 210, 90);

const DICO: &str = include_str!("donnees/mots.txt");
pub const COURANTS: &str = include_str!("donnees/mots_courants.txt");

fn h(n: usize) -> usize {
    hasard(n as u64) as usize
}

/// Décode la liste : chaque mot commence par un chiffre (lettres reprises du mot précédent).
pub fn decoder(s: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::with_capacity(190_000);
    let mut cour = String::new();
    let mut suffixe = String::new();
    let mut garde: Option<usize> = None;
    let fin = |cour: &mut String, suffixe: &mut String, garde: Option<usize>, v: &mut Vec<String>| {
        if let Some(k) = garde {
            cour.truncate(k);
            cour.push_str(&suffixe.to_ascii_uppercase());
            v.push(cour.clone());
            suffixe.clear();
        }
    };
    for c in s.chars() {
        if c.is_ascii_digit() {
            fin(&mut cour, &mut suffixe, garde, &mut v);
            garde = Some(c as usize - '0' as usize);
        } else {
            suffixe.push(c);
        }
    }
    fin(&mut cour, &mut suffixe, garde, &mut v);
    v
}

pub fn dico() -> &'static (Vec<String>, HashSet<String>) {
    static D: OnceLock<(Vec<String>, HashSet<String>)> = OnceLock::new();
    D.get_or_init(|| {
        let v = decoder(DICO);
        let s = v.iter().cloned().collect();
        (v, s)
    })
}

/// Majuscules sans accents (« Élève » → « ELEVE »).
pub fn sans_accents(s: &str) -> String {
    let mut r = String::new();
    for c in s.chars() {
        let x = match c {
            'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => "A",
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => "E",
            'î' | 'ï' | 'Î' | 'Ï' => "I",
            'ô' | 'ö' | 'Ô' | 'Ö' => "O",
            'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => "U",
            'ç' | 'Ç' => "C",
            'ÿ' => "Y",
            'œ' | 'Œ' => "OE",
            'æ' | 'Æ' => "AE",
            c if c.is_ascii_alphabetic() => {
                r.push(c.to_ascii_uppercase());
                continue;
            }
            _ => continue,
        };
        r.push_str(x);
    }
    r
}

pub fn existe(mot: &str) -> bool {
    dico().1.contains(&sans_accents(mot))
}

fn compte(lettres: &str) -> [u8; 26] {
    let mut c = [0u8; 26];
    for b in lettres.bytes() {
        if b.is_ascii_uppercase() {
            c[(b - b'A') as usize] += 1;
        }
    }
    c
}

/// Le mot s'écrit-il avec ces lettres (chacune une seule fois) ?
pub fn tient(mot: &str, lettres: &str) -> bool {
    let (a, b) = (compte(mot), compte(lettres));
    (0..26).all(|k| a[k] <= b[k])
}

/// Les plus longs mots du dictionnaire faisables avec ces lettres (au plus `n`).
pub fn meilleurs_mots(lettres: &str, n: usize) -> Vec<String> {
    let b = compte(lettres);
    let mut v: Vec<&String> = dico().0.iter().filter(|m| m.len() <= lettres.len()).filter(|m| {
        let a = compte(m);
        (0..26).all(|k| a[k] <= b[k])
    }).collect();
    v.sort_by_key(|m| std::cmp::Reverse(m.len()));
    v.into_iter().take(n).cloned().collect()
}

// ===================================================================================================
// Le compte est bon
// ===================================================================================================

pub const PLAQUES: [u32; 24] = [1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 25, 50, 75, 100];

/// Meilleure solution : (valeur atteinte, étapes « 75 × 4 = 300 »).
pub fn resoudre(plaques: &[u32], cible: u32) -> (u32, Vec<String>) {
    fn chercher(v: &mut Vec<u32>, cible: u32, etapes: &mut Vec<String>, best: &mut (u32, Vec<String>)) {
        for &x in v.iter() {
            if x.abs_diff(cible) < best.0.abs_diff(cible) || (x.abs_diff(cible) == best.0.abs_diff(cible) && etapes.len() < best.1.len() && x == best.0) {
                *best = (x, etapes.clone());
            }
        }
        if best.0 == cible && best.1.len() <= etapes.len() {
            return;
        }
        let n = v.len();
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let (a, b) = (v[i], v[j]);
                let mut essais: Vec<(u32, char)> = vec![];
                if i < j {
                    essais.push((a + b, '+'));
                    if a > 1 && b > 1 {
                        essais.push((a * b, '×'));
                    }
                }
                if a > b {
                    essais.push((a - b, '-'));
                }
                if b > 1 && a % b == 0 {
                    essais.push((a / b, '÷'));
                }
                for (r, op) in essais {
                    let mut w: Vec<u32> = v.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, x)| *x).collect();
                    w.push(r);
                    etapes.push(format!("{a} {op} {b} = {r}"));
                    chercher(&mut w, cible, etapes, best);
                    etapes.pop();
                    if best.0 == cible && best.1.len() <= etapes.len() + 1 {
                        return;
                    }
                }
            }
        }
    }
    let mut best = (plaques.first().copied().unwrap_or(0), vec![]);
    chercher(&mut plaques.to_vec(), cible, &mut vec![], &mut best);
    best
}

pub fn appliquer(a: u32, b: u32, op: char) -> Option<u32> {
    match op {
        '+' => Some(a + b),
        '-' => (a > b).then(|| a - b),
        '×' => Some(a * b),
        '÷' => (b != 0 && a % b == 0).then(|| a / b),
        _ => None,
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Scores {
    comptes_trouves: u32,
    comptes_joues: u32,
    meilleur_mot: String,
    mots_joues: u32,
    points: u32,
}

pub struct ChiffresLettres {
    lettres_mode: bool,
    s: Scores,
    // chiffres
    plaques: Vec<(u32, bool)>,
    cible: u32,
    choix: Option<usize>,
    op: Option<char>,
    etapes: Vec<(String, Vec<(u32, bool)>)>,
    solution: Option<(u32, Vec<String>)>,
    // lettres
    tirage: String,
    saisie: String,
    proposes: Vec<(String, bool, String)>,
    meilleurs: Vec<String>,
    debut: Instant,
    duree: u64,
    fini: bool,
}

impl ChiffresLettres {
    pub fn new() -> Self {
        let mut c = ChiffresLettres { lettres_mode: false, s: charger("chiffres_lettres"), plaques: vec![], cible: 0, choix: None, op: None, etapes: vec![], solution: None, tirage: String::new(), saisie: String::new(), proposes: vec![], meilleurs: vec![], debut: Instant::now(), duree: 60, fini: false };
        c.nouveau_compte();
        c
    }

    fn nouveau_compte(&mut self) {
        let mut sac = PLAQUES.to_vec();
        self.plaques.clear();
        for _ in 0..6 {
            let k = h(sac.len());
            self.plaques.push((sac.remove(k), true));
        }
        self.cible = 100 + h(900) as u32;
        self.choix = None;
        self.op = None;
        self.etapes.clear();
        self.solution = None;
        self.debut = Instant::now();
        self.fini = false;
        self.s.comptes_joues += 1;
        enregistrer("chiffres_lettres", &self.s);
    }

    fn nouvelles_lettres(&mut self, voyelles: usize) {
        // fréquences proches du français
        const V: &str = "AAAAAAAEEEEEEEEEEEIIIIIIOOOOOUUUUUY";
        const C: &str = "BBCCCDDDDFFGGHHJKLLLLLMMMMNNNNNNNPPPPQRRRRRRSSSSSSSTTTTTTTVVWXZ";
        let mut t: Vec<char> = (0..10).map(|k| {
            let s = if k < voyelles { V } else { C };
            s.as_bytes()[h(s.len())] as char
        }).collect();
        for i in (1..t.len()).rev() {
            t.swap(i, h(i + 1));
        }
        self.tirage = t.into_iter().collect();
        self.saisie.clear();
        self.proposes.clear();
        self.meilleurs.clear();
        self.debut = Instant::now();
        self.fini = false;
    }

    fn proposer(&mut self) {
        let m = sans_accents(self.saisie.trim());
        self.saisie.clear();
        if m.is_empty() || self.proposes.iter().any(|p| p.0 == m) {
            return;
        }
        let (ok, pourquoi) = if !tient(&m, &self.tirage) {
            (false, "pas avec ces lettres".to_string())
        } else if !existe(&m) {
            (false, "pas dans le dictionnaire".to_string())
        } else {
            (true, format!("{} lettres", m.len()))
        };
        if ok && m.len() > self.s.meilleur_mot.len() {
            self.s.meilleur_mot = m.clone();
        }
        self.proposes.push((m, ok, pourquoi));
    }

    fn finir_lettres(&mut self) {
        if self.fini {
            return;
        }
        self.fini = true;
        self.meilleurs = meilleurs_mots(&self.tirage, 8);
        let mien = self.proposes.iter().filter(|p| p.1).map(|p| p.0.len()).max().unwrap_or(0);
        self.s.points += mien as u32;
        self.s.mots_joues += 1;
        enregistrer("chiffres_lettres", &self.s);
    }

    fn ui_chiffres(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("🎯 {}", self.cible)).size(40.0).strong().color(OR));
            ui.add_space(20.0);
            let reste = self.duree.saturating_sub(self.debut.elapsed().as_secs());
            if self.solution.is_none() {
                ui.label(RichText::new(format!("⏱ {reste} s")).size(22.0).color(if reste < 10 { ROSE } else { Color32::GRAY }));
                if reste > 0 {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                }
            }
        });
        ui.add_space(6.0);
        // plaques
        let mut clic = None;
        ui.horizontal_wrapped(|ui| {
            for (k, (v, libre)) in self.plaques.iter().enumerate() {
                if !*libre {
                    continue;
                }
                let choisie = self.choix == Some(k);
                let b = egui::Button::new(RichText::new(v.to_string()).size(26.0).strong()).min_size(egui::vec2(72.0, 56.0)).fill(if choisie { ROSE.gamma_multiply(0.7) } else { ui.visuals().widgets.inactive.bg_fill });
                if ui.add(b).clicked() {
                    clic = Some(k);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for op in ['+', '-', '×', '÷'] {
                let b = egui::Button::new(RichText::new(op.to_string()).size(26.0)).min_size(egui::vec2(56.0, 46.0)).selected(self.op == Some(op));
                if ui.add(b).clicked() && self.choix.is_some() {
                    self.op = Some(op);
                }
            }
            if ui.add_enabled(!self.etapes.is_empty(), egui::Button::new("↶ Annuler")).clicked() {
                if let Some((_, avant)) = self.etapes.pop() {
                    self.plaques = avant;
                }
                self.choix = None;
                self.op = None;
            }
        });
        if let Some(k) = clic {
            match (self.choix, self.op) {
                (Some(a), Some(op)) if a != k => {
                    let (x, y) = (self.plaques[a].0, self.plaques[k].0);
                    match appliquer(x, y, op) {
                        Some(r) => {
                            let avant = self.plaques.clone();
                            self.plaques[a].1 = false;
                            self.plaques[k] = (r, true);
                            self.etapes.push((format!("{x} {op} {y} = {r}"), avant));
                            self.choix = Some(k);
                            self.op = None;
                            if r == self.cible && self.solution.is_none() {
                                self.s.comptes_trouves += 1;
                                enregistrer("chiffres_lettres", &self.s);
                            }
                        }
                        None => {
                            self.op = None;
                        }
                    }
                }
                (Some(a), None) if a == k => self.choix = None,
                _ => {
                    self.choix = Some(k);
                    self.op = None;
                }
            }
        }
        ui.weak("Clique un nombre, une opération, puis un autre nombre. Pas de nombres négatifs ni de divisions avec reste.");
        for (e, _) in &self.etapes {
            ui.label(RichText::new(e).size(18.0).monospace());
        }
        let proche = self.plaques.iter().filter(|p| p.1).map(|p| p.0).min_by_key(|v| v.abs_diff(self.cible)).unwrap_or(0);
        if self.plaques.iter().any(|p| p.1 && p.0 == self.cible) {
            ui.label(RichText::new("🎉 Le compte est bon !").size(24.0).color(VERT).strong());
        } else if !self.etapes.is_empty() {
            ui.label(format!("Le plus proche pour l'instant : {proche} (à {})", proche.abs_diff(self.cible)));
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(RichText::new("🔄 Nouveau tirage").size(16.0)).clicked() {
                self.nouveau_compte();
            }
            if self.solution.is_none() && ui.button("💡 Voir la solution").clicked() {
                let p: Vec<u32> = self.etapes.first().map(|e| &e.1).unwrap_or(&self.plaques).iter().map(|x| x.0).collect();
                self.solution = Some(resoudre(&p, self.cible));
            }
        });
        if let Some((v, et)) = &self.solution {
            ui.group(|ui| {
                if *v == self.cible {
                    ui.strong(format!("Solution en {} étapes :", et.len()));
                } else {
                    ui.strong(format!("Impossible de faire {} : le plus proche est {v}", self.cible));
                }
                for e in et {
                    ui.monospace(e);
                }
            });
        }
        ui.weak(format!("Trouvés : {} sur {} tirages", self.s.comptes_trouves, self.s.comptes_joues));
    }

    fn ui_lettres(&mut self, ui: &mut egui::Ui) {
        if self.tirage.is_empty() {
            ui.label("Combien de voyelles ?");
            ui.horizontal_wrapped(|ui| {
                for n in 2..=6 {
                    if ui.button(RichText::new(format!("{n} voyelles")).size(16.0)).clicked() {
                        self.nouvelles_lettres(n);
                    }
                }
                if ui.button(RichText::new("🎲 Au hasard").size(16.0)).clicked() {
                    self.nouvelles_lettres(3 + h(3));
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            let lt = (ui.available_width() / self.tirage.chars().count().max(1) as f32 - ui.spacing().item_spacing.x).min(46.0);
            for c in self.tirage.chars() {
                let (r, p) = ui.allocate_painter(egui::vec2(lt, 54.0), egui::Sense::hover());
                p.rect_filled(r.rect.shrink(2.0), 6.0, Color32::from_rgb(40, 70, 140));
                p.text(r.rect.center(), egui::Align2::CENTER_CENTER, c, egui::FontId::proportional(30.0), Color32::WHITE);
            }
        });
        let reste = self.duree.saturating_sub(self.debut.elapsed().as_secs());
        if !self.fini {
            if reste == 0 {
                self.finir_lettres();
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            }
        }
        ui.horizontal_wrapped(|ui| {
            if !self.fini {
                ui.label(RichText::new(format!("⏱ {reste} s")).size(20.0).color(if reste < 10 { ROSE } else { Color32::GRAY }));
                let r = ui.add(egui::TextEdit::singleline(&mut self.saisie).hint_text("ton mot").font(egui::TextStyle::Heading).desired_width(220.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.proposer();
                    r.request_focus();
                }
                if ui.button("✔ Proposer").clicked() {
                    self.proposer();
                }
                if ui.button("⏹ J'ai fini").clicked() {
                    self.finir_lettres();
                }
            } else {
                if ui.button(RichText::new("🔄 Nouveau tirage").size(16.0)).clicked() {
                    self.tirage.clear();
                }
            }
        });
        for (m, ok, pourquoi) in self.proposes.iter().rev() {
            ui.label(RichText::new(format!("{} {m} — {pourquoi}", if *ok { "✅" } else { "❌" })).color(if *ok { VERT } else { Color32::GRAY }));
        }
        if self.fini {
            let mien = self.proposes.iter().filter(|p| p.1).map(|p| p.0.len()).max().unwrap_or(0);
            ui.separator();
            ui.strong(format!("Ton meilleur : {mien} lettres. Les plus longs possibles :"));
            ui.horizontal_wrapped(|ui| {
                for m in &self.meilleurs {
                    ui.label(RichText::new(format!("{m} ({})", m.len())).color(if m.len() == mien { VERT } else { OR }));
                }
            });
        }
        ui.weak(format!("Total : {} points en {} tirages · ton plus long mot : {}", self.s.points, self.s.mots_joues, if self.s.meilleur_mot.is_empty() { "—" } else { &self.s.meilleur_mot }));
    }
}

impl Outil for ChiffresLettres {
    fn nom(&self) -> &'static str {
        "🔢 Le compte est bon et le mot le plus long"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(!self.lettres_mode, RichText::new("🔢 Le compte est bon").size(18.0)).clicked() {
                self.lettres_mode = false;
            }
            if ui.selectable_label(self.lettres_mode, RichText::new("🔤 Le mot le plus long").size(18.0)).clicked() {
                self.lettres_mode = true;
            }
            if ui.available_size_before_wrap().x < 280.0 {
                ui.end_row();
            }
            ui.add(egui::Slider::new(&mut self.duree, 30..=180).text("secondes").integer());
        });
        ui.separator();
        if self.lettres_mode {
            self.ui_lettres(ui);
        } else {
            self.ui_chiffres(ui);
        }
    }
}

// ===================================================================================================
// Anagrammes du jour
// ===================================================================================================

/// Les 8 mots du jour (de 5 à 9 lettres), les mêmes pour tout le monde.
pub fn mots_du_jour(jour: i64) -> Vec<String> {
    let liste: Vec<&str> = COURANTS.lines().filter(|l| !l.is_empty()).collect();
    let mut s = (jour as u64).wrapping_mul(0x2545_F491_4F6C_DD1D) | 1;
    let mut r = move |n: usize| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s % n as u64) as usize
    };
    let mut v = vec![];
    for lg in [5, 5, 6, 6, 7, 7, 8, 9] {
        let c: Vec<&&str> = liste.iter().filter(|m| sans_accents(m).len() == lg && !v.contains(&m.to_string())).collect();
        if !c.is_empty() {
            v.push(c[r(c.len())].to_string());
        }
    }
    v
}

pub fn melanger_mot(mot: &str, graine: u64) -> String {
    let mut c: Vec<char> = sans_accents(mot).chars().collect();
    let mut s = graine | 1;
    for _ in 0..8 {
        for i in (1..c.len()).rev() {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            c.swap(i, (s % (i as u64 + 1)) as usize);
        }
        if c.iter().collect::<String>() != sans_accents(mot) {
            break;
        }
    }
    c.into_iter().collect()
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct EtatAnagrammes {
    jour: i64,
    trouves: Vec<bool>,
    indices: Vec<usize>,
    secondes: u64,
    serie: u32,
    dernier_jour_fini: i64,
    jours_finis: u32,
}

pub struct Anagrammes {
    e: EtatAnagrammes,
    mots: Vec<String>,
    melanges: Vec<String>,
    actuel: usize,
    saisie: String,
    message: String,
    debut: Instant,
}

impl Anagrammes {
    pub fn new() -> Self {
        let mut a = Anagrammes { e: charger("anagrammes"), mots: vec![], melanges: vec![], actuel: 0, saisie: String::new(), message: String::new(), debut: Instant::now() };
        a.preparer();
        a
    }

    fn preparer(&mut self) {
        let j = crate::minijeux4::jour_local();
        self.mots = mots_du_jour(j);
        self.melanges = self.mots.iter().enumerate().map(|(k, m)| melanger_mot(m, (j as u64) * 31 + k as u64 * 7919)).collect();
        if self.e.jour != j || self.e.trouves.len() != self.mots.len() {
            self.e.jour = j;
            self.e.trouves = vec![false; self.mots.len()];
            self.e.indices = vec![0; self.mots.len()];
            self.e.secondes = 0;
        }
        self.actuel = self.e.trouves.iter().position(|t| !t).unwrap_or(0);
    }

    fn essayer(&mut self) {
        let k = self.actuel;
        let m = sans_accents(self.saisie.trim());
        self.saisie.clear();
        if m.is_empty() {
            return;
        }
        let cible = sans_accents(&self.mots[k]);
        // tout mot du dictionnaire avec exactement les mêmes lettres est accepté
        if m == cible || (m.len() == cible.len() && compte(&m) == compte(&cible) && existe(&m)) {
            self.e.trouves[k] = true;
            self.message = format!("✅ {} !", self.mots[k]);
            if self.e.trouves.iter().all(|t| *t) {
                if self.e.dernier_jour_fini == self.e.jour - 1 {
                    self.e.serie += 1;
                } else if self.e.dernier_jour_fini != self.e.jour {
                    self.e.serie = 1;
                }
                if self.e.dernier_jour_fini != self.e.jour {
                    self.e.jours_finis += 1;
                }
                self.e.dernier_jour_fini = self.e.jour;
            }
            if let Some(n) = self.e.trouves.iter().position(|t| !t) {
                self.actuel = n;
            }
        } else if m.len() != cible.len() {
            self.message = format!("Il faut {} lettres.", cible.len());
        } else if compte(&m) != compte(&cible) {
            self.message = "Ce ne sont pas les mêmes lettres.".into();
        } else {
            self.message = "Mêmes lettres, mais ce mot n'est pas dans le dictionnaire.".into();
        }
        enregistrer("anagrammes", &self.e);
    }
}

impl Outil for Anagrammes {
    fn nom(&self) -> &'static str {
        "🔀 Anagrammes du jour"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        let n = self.e.trouves.iter().filter(|t| **t).count();
        (n < self.mots.len()).then(|| format!("{n}/{} anagrammes trouvées aujourd'hui", self.mots.len()))
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.e.jour != crate::minijeux4::jour_local() {
            self.preparer();
        }
        let n = self.e.trouves.iter().filter(|t| **t).count();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{n} / {} trouvées", self.mots.len())).size(20.0).strong());
            ui.label(format!("🔥 série : {} jour(s) · {} jours terminés en tout", self.e.serie, self.e.jours_finis));
        });
        ui.weak("Remets les lettres dans l'ordre. Les mêmes mots pour tout le monde aujourd'hui : compare avec tes amis !");
        ui.add_space(6.0);
        for k in 0..self.mots.len() {
            let choisi = k == self.actuel;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let r = ui.selectable_label(choisi, RichText::new(format!("{}.", k + 1)).size(18.0));
                if r.clicked() && !self.e.trouves[k] {
                    self.actuel = k;
                    self.message.clear();
                }
                let lettres: Vec<char> = self.melanges[k].chars().collect();
                let sol: Vec<char> = sans_accents(&self.mots[k]).chars().collect();
                let lt = (ui.available_width() / lettres.len().max(1) as f32 - 2.0).min(34.0); // tient sur un écran de téléphone
                for (i, c) in lettres.iter().enumerate() {
                    let (montre, fond) = if self.e.trouves[k] {
                        (sol[i], Color32::from_rgb(50, 120, 70))
                    } else if i < self.e.indices[k] {
                        (sol[i], Color32::from_rgb(140, 110, 30))
                    } else {
                        (*c, if choisi { Color32::from_rgb(60, 80, 150) } else { Color32::from_rgb(55, 55, 70) })
                    };
                    let (r, p) = ui.allocate_painter(egui::vec2(lt, 40.0), egui::Sense::click());
                    p.rect_filled(r.rect.shrink(2.0), 5.0, fond);
                    p.text(r.rect.center(), egui::Align2::CENTER_CENTER, montre, egui::FontId::proportional(22.0), Color32::WHITE);
                    if r.clicked() && !self.e.trouves[k] {
                        self.actuel = k;
                    }
                }
                if self.e.trouves[k] {
                    ui.label(RichText::new(&self.mots[k]).color(VERT));
                }
            });
        }
        ui.add_space(6.0);
        if n < self.mots.len() {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Mot {} :", self.actuel + 1));
                let r = ui.add(egui::TextEdit::singleline(&mut self.saisie).hint_text("ta réponse").font(egui::TextStyle::Heading).desired_width(200.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.essayer();
                    r.request_focus();
                }
                if ui.button("✔").clicked() {
                    self.essayer();
                }
                let k = self.actuel;
                if ui.button("💡 Une lettre").on_hover_text("Montre la lettre suivante").clicked() && self.e.indices[k] < self.mots[k].len().saturating_sub(1) {
                    self.e.indices[k] += 1;
                    enregistrer("anagrammes", &self.e);
                }
            });
        } else {
            ui.label(RichText::new("🎉 Bravo, tout est trouvé ! Reviens demain pour de nouveaux mots.").size(18.0).color(VERT));
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        let _ = self.debut;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionnaire() {
        let (v, s) = dico();
        assert!(v.len() > 150_000);
        assert!(s.contains("MAISON") && s.contains("ELEVE") && s.contains("ARBRE"));
        assert!(existe("élève") && !existe("xqzt"));
        assert!(v.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn compte_est_bon() {
        let (v, e) = resoudre(&[75, 4, 3, 1, 2, 10], 302);
        assert_eq!(v, 302);
        assert!(!e.is_empty());
        let (v, _) = resoudre(&[1, 1, 2, 2, 3, 3], 999);
        assert!(v < 999);
        assert_eq!(appliquer(7, 2, '÷'), None);
        assert_eq!(appliquer(2, 7, '-'), None);
    }

    #[test]
    fn lettres() {
        assert!(tient("MAISON", "NOSIAMEXRT"));
        assert!(!tient("MAISONS", "NOSIAMEXRT"));
        let m = meilleurs_mots("MAISONETRU", 3);
        assert!(m[0].len() >= 8);
        assert!(m.iter().all(|x| existe(x)));
    }

    #[test]
    fn anagrammes() {
        let a = mots_du_jour(20_000);
        assert_eq!(a.len(), 8);
        assert_eq!(a, mots_du_jour(20_000));
        assert_ne!(a, mots_du_jour(20_001));
        for (k, m) in a.iter().enumerate() {
            let x = melanger_mot(m, k as u64 + 3);
            assert_eq!(compte(&x), compte(&sans_accents(m)));
        }
    }
}
