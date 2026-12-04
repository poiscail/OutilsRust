//! 🖍 Monstres dessinés : dessine un monstre, il prend vie (il respire, marche, cligne des yeux)
//! et se bat contre tes autres monstres, des monstres sauvages, ou ceux de tes amis grâce à un code.
//!
//! Ses forces viennent du dessin lui-même : la couleur dominante donne son élément (rouge = feu,
//! bleu = eau, vert = plante, jaune = foudre, noir ou violet = ombre), les pointes donnent l'attaque,
//! les traits épais et les formes fermées la défense, un petit monstre est plus rapide.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use base64::Engine;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

const OR: Color32 = Color32::from_rgb(250, 210, 90);
const ROUGE: Color32 = Color32::from_rgb(230, 90, 80);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

fn alea() -> f32 {
    hasard(1_000_000) as f32 / 1_000_000.0
}

/// Les couleurs du crayon : (nom, couleur).
pub const PALETTE: [(&str, (u8, u8, u8)); 10] = [
    ("noir", (30, 30, 35)),
    ("rouge", (220, 50, 45)),
    ("orange", (245, 140, 30)),
    ("jaune", (245, 210, 40)),
    ("vert", (60, 170, 70)),
    ("bleu", (50, 110, 220)),
    ("violet", (140, 70, 190)),
    ("rose", (240, 120, 170)),
    ("marron", (130, 85, 45)),
    ("blanc", (245, 245, 245)),
];

fn couleur(c: u8) -> Color32 {
    let (_, (r, g, b)) = PALETTE[(c as usize).min(PALETTE.len() - 1)];
    Color32::from_rgb(r, g, b)
}

/// Un trait du dessin. Les points sont dans un carré de 0 à 1000.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Trait {
    pub c: u8,
    pub e: u8,
    pub pts: Vec<[i16; 2]>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Monstre {
    pub nom: String,
    pub traits: Vec<Trait>,
    pub niveau: u32,
    pub xp: u32,
    pub victoires: u32,
    pub defaites: u32,
    pub yeux: bool,
}

impl Default for Monstre {
    fn default() -> Self {
        Monstre { nom: String::new(), traits: vec![], niveau: 1, xp: 0, victoires: 0, defaites: 0, yeux: true }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    Feu,
    Eau,
    Plante,
    Foudre,
    Ombre,
    Neutre,
}

impl Element {
    pub fn nom(self) -> &'static str {
        match self {
            Element::Feu => "🔥 Feu",
            Element::Eau => "💧 Eau",
            Element::Plante => "🌿 Plante",
            Element::Foudre => "⚡ Foudre",
            Element::Ombre => "🌑 Ombre",
            Element::Neutre => "⭐ Neutre",
        }
    }

    pub fn special(self) -> &'static str {
        match self {
            Element::Feu => "Souffle brûlant (gros dégâts + brûlure)",
            Element::Eau => "Vague soignante (rend 30 % des PV)",
            Element::Plante => "Racines (soigne un peu à chaque tour)",
            Element::Foudre => "Double éclair (frappe deux fois)",
            Element::Ombre => "Disparition (la prochaine attaque le rate)",
            Element::Neutre => "Cri de guerre (attaque +30 %)",
        }
    }

    /// Bonus d'un élément contre un autre.
    pub fn contre(self, autre: Element) -> f32 {
        use Element::*;
        match (self, autre) {
            (Feu, Plante) | (Plante, Eau) | (Eau, Feu) | (Foudre, Eau) | (Plante, Foudre) => 1.5,
            (Plante, Feu) | (Eau, Plante) | (Feu, Eau) | (Eau, Foudre) | (Foudre, Plante) => 0.7,
            _ => 1.0,
        }
    }

    fn couleur(self) -> Color32 {
        match self {
            Element::Feu => Color32::from_rgb(255, 120, 30),
            Element::Eau => Color32::from_rgb(70, 150, 255),
            Element::Plante => Color32::from_rgb(80, 200, 80),
            Element::Foudre => Color32::from_rgb(255, 230, 60),
            Element::Ombre => Color32::from_rgb(120, 60, 160),
            Element::Neutre => Color32::from_rgb(230, 230, 230),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forces {
    pub pv: f32,
    pub attaque: f32,
    pub defense: f32,
    pub vitesse: f32,
    pub element: Element,
    pub pointes: u32,
    pub fermees: u32,
}

fn longueur(t: &Trait) -> f32 {
    t.pts.windows(2).map(|w| ((w[1][0] - w[0][0]) as f32).hypot((w[1][1] - w[0][1]) as f32)).sum()
}

/// Rectangle qui contient le dessin : (x min, y min, x max, y max).
pub fn cadre(traits: &[Trait]) -> Option<[f32; 4]> {
    let mut c = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in traits.iter().flat_map(|t| t.pts.iter()) {
        c[0] = c[0].min(p[0] as f32);
        c[1] = c[1].min(p[1] as f32);
        c[2] = c[2].max(p[0] as f32);
        c[3] = c[3].max(p[1] as f32);
    }
    (c[0] <= c[2]).then_some(c)
}

impl Monstre {
    /// Les forces du monstre, tirées de son dessin et de son niveau.
    pub fn forces(&self) -> Forces {
        let Some(c) = cadre(&self.traits) else {
            return Forces { pv: 50.0, attaque: 20.0, defense: 20.0, vitesse: 20.0, element: Element::Neutre, pointes: 0, fermees: 0 };
        };
        let (w, h) = ((c[2] - c[0]).max(20.0), (c[3] - c[1]).max(20.0));
        let aire = (w * h / 1_000_000.0).clamp(0.0, 1.0);
        // encre par couleur
        let mut encre = [0.0f32; 10];
        let mut pointes = 0;
        let mut fermees = 0;
        let mut epaisseur = 0.0;
        let mut total = 0.0;
        for t in &self.traits {
            let l = longueur(t);
            encre[(t.c as usize).min(9)] += l * t.e as f32;
            epaisseur += t.e as f32 * l;
            total += l;
            // pointes : virages très serrés
            for w in t.pts.windows(3) {
                let a = Vec2::new((w[1][0] - w[0][0]) as f32, (w[1][1] - w[0][1]) as f32);
                let b = Vec2::new((w[2][0] - w[1][0]) as f32, (w[2][1] - w[1][1]) as f32);
                if a.length() > 4.0 && b.length() > 4.0 && a.normalized().dot(b.normalized()) < -0.3 {
                    pointes += 1;
                }
            }
            if t.pts.len() > 6 && l > 150.0 {
                let (d, f) = (t.pts[0], t.pts[t.pts.len() - 1]);
                if ((d[0] - f[0]) as f32).hypot((d[1] - f[1]) as f32) < 60.0 {
                    fermees += 1;
                }
            }
        }
        let epaisseur = if total > 0.0 { epaisseur / total } else { 4.0 };
        let dominante = (0..10).max_by(|a, b| encre[*a].total_cmp(&encre[*b])).unwrap_or(0);
        let element = match dominante {
            1 | 2 => Element::Feu,
            5 => Element::Eau,
            4 => Element::Plante,
            3 => Element::Foudre,
            0 | 6 => Element::Ombre,
            _ => Element::Neutre,
        };
        // valeurs brutes, puis on partage un même total : gribouiller plus ne rend pas plus fort
        let att = 1.0 + pointes.min(30) as f32 * 0.25 + if element == Element::Feu { 1.0 } else { 0.0 };
        let def = 1.0 + (epaisseur / 6.0).min(3.0) + fermees.min(6) as f32 * 0.4;
        let vit = 1.0 + (1.0 - aire) * 3.0 + (w / h).max(h / w).min(4.0) * 0.3;
        let somme = att + def + vit;
        let bonus = 1.0 + (self.niveau.max(1) - 1) as f32 * 0.08;
        let budget = 75.0 * bonus;
        Forces {
            pv: (70.0 + aire * 50.0 + fermees.min(6) as f32 * 3.0) * bonus,
            attaque: budget * att / somme,
            defense: budget * def / somme,
            vitesse: budget * vit / somme,
            element,
            pointes,
            fermees,
        }
    }

    pub fn gagner_xp(&mut self, n: u32) -> bool {
        self.xp += n;
        let mut monte = false;
        while self.xp >= 100 && self.niveau < 20 {
            self.xp -= 100;
            self.niveau += 1;
            monte = true;
        }
        monte
    }

    // ---------------- code à partager ----------------

    /// Code court pour donner son monstre à un ami.
    pub fn code(&self) -> String {
        let mut b = vec![1u8];
        let nom: String = self.nom.chars().take(24).collect();
        b.push(nom.len() as u8);
        b.extend(nom.as_bytes());
        b.push(self.niveau.min(255) as u8);
        b.push(self.yeux as u8);
        let traits: Vec<&Trait> = self.traits.iter().filter(|t| !t.pts.is_empty()).take(255).collect();
        b.push(traits.len() as u8);
        for t in traits {
            // les grands sauts sont coupés en petits pas qui tiennent sur un octet
            let mut pts = vec![t.pts[0]];
            for p in &t.pts[1..] {
                loop {
                    let d = *pts.last().unwrap();
                    let (dx, dy) = (p[0] - d[0], p[1] - d[1]);
                    if dx.abs() <= 127 && dy.abs() <= 127 {
                        pts.push(*p);
                        break;
                    }
                    pts.push([d[0] + dx.clamp(-127, 127), d[1] + dy.clamp(-127, 127)]);
                }
            }
            let pts = &pts[..pts.len().min(65535)];
            b.push(t.c);
            b.push(t.e);
            b.extend((pts.len() as u16).to_le_bytes());
            b.extend((pts[0][0].clamp(0, 1000) as u16).to_le_bytes());
            b.extend((pts[0][1].clamp(0, 1000) as u16).to_le_bytes());
            for w in pts.windows(2) {
                b.push((w[1][0] - w[0][0]) as i8 as u8);
                b.push((w[1][1] - w[0][1]) as i8 as u8);
            }
        }
        format!("MONSTRE:{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b))
    }

    pub fn depuis_code(s: &str) -> Option<Monstre> {
        let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s.trim().strip_prefix("MONSTRE:")?.trim()).ok()?;
        let mut i = 0;
        let mut lire = |n: usize| -> Option<&[u8]> {
            let r = b.get(i..i + n)?;
            i += n;
            Some(r)
        };
        if lire(1)?[0] != 1 {
            return None;
        }
        let n = lire(1)?[0] as usize;
        let nom = String::from_utf8(lire(n)?.to_vec()).ok()?;
        let niveau = (lire(1)?[0] as u32).clamp(1, 20);
        let yeux = lire(1)?[0] != 0;
        let nt = lire(1)?[0] as usize;
        let mut traits = vec![];
        for _ in 0..nt {
            let c = lire(1)?[0].min(9);
            let e = lire(1)?[0].clamp(1, 40);
            let np = u16::from_le_bytes(lire(2)?.try_into().ok()?) as usize;
            let x = u16::from_le_bytes(lire(2)?.try_into().ok()?) as i16;
            let y = u16::from_le_bytes(lire(2)?.try_into().ok()?) as i16;
            let mut pts = vec![[x, y]];
            for _ in 1..np {
                let d = lire(2)?;
                let p = *pts.last()?;
                pts.push([(p[0] + d[0] as i8 as i16).clamp(0, 1000), (p[1] + d[1] as i8 as i16).clamp(0, 1000)]);
            }
            traits.push(Trait { c, e, pts });
        }
        Some(Monstre { nom, traits, niveau, xp: 0, victoires: 0, defaites: 0, yeux })
    }
}

/// Un monstre sauvage dessiné au hasard : un corps, des pointes, des pattes.
pub fn sauvage(niveau: u32) -> Monstre {
    const NOMS: [&str; 12] = ["Gribouille", "Patatrak", "Ronchon", "Zigzag", "Pikoulou", "Bouboule", "Krakos", "Mimolet", "Tentacul", "Brindille", "Flamèche", "Glouglou"];
    let c = [1u8, 2, 3, 4, 5, 6, 0, 7][hasard(8) as usize];
    let mut traits = vec![];
    let (cx, cy) = (500.0, 520.0);
    let (rx, ry) = (160.0 + alea() * 160.0, 130.0 + alea() * 150.0);
    let piques = hasard(4) as usize * 3;
    let mut corps = vec![];
    for k in 0..=60 {
        let a = k as f32 / 60.0 * TAU;
        let mut r = 1.0 + 0.08 * (a * 3.0 + rx).sin();
        if piques > 0 && (a * piques as f32 / TAU).fract() < 0.12 && a.sin() < 0.2 {
            r += 0.35;
        }
        corps.push([(cx + a.cos() * rx * r) as i16, (cy + a.sin() * ry * r) as i16]);
    }
    traits.push(Trait { c, e: 8, pts: corps });
    // pattes
    for k in 0..(2 + hasard(3) as usize) {
        let x = cx - rx * 0.6 + k as f32 * rx * 1.2 / 3.0;
        let y = cy + ry * 0.85;
        traits.push(Trait { c, e: 7, pts: vec![[x as i16, y as i16], [(x + 10.0) as i16, (y + 90.0) as i16], [(x + 40.0) as i16, (y + 95.0) as i16]] });
    }
    // bouche
    let mut bouche = vec![];
    for k in 0..=10 {
        let t = k as f32 / 10.0;
        bouche.push([(cx - 60.0 + 120.0 * t) as i16, (cy + 40.0 + if k % 2 == 0 { 0.0 } else { 25.0 }) as i16]);
    }
    traits.push(Trait { c: 0, e: 5, pts: bouche });
    Monstre { nom: NOMS[hasard(NOMS.len() as u64) as usize].into(), traits, niveau: niveau.clamp(1, 20), yeux: true, ..Default::default() }
}

/// Dessine un monstre dans `zone`, vivant : il respire, ondule, cligne des yeux.
/// `regard` : direction où il regarde (-1 gauche, 1 droite) ; `pas` : il marche ; `rouge` : il vient d'être touché.
pub fn dessiner(p: &egui::Painter, m: &Monstre, zone: Rect, t: f32, regard: f32, pas: bool, rouge: f32, graine: f32) {
    let Some(c) = cadre(&m.traits) else { return };
    let (w, h) = ((c[2] - c[0]).max(1.0), (c[3] - c[1]).max(1.0));
    let s = (zone.width() / w).min(zone.height() / h) * 0.9;
    let centre = Pos2::new((c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0);
    let saut = if pas { (t * 7.0 + graine).sin().abs() * zone.height() * 0.06 } else { 0.0 };
    let respire = 1.0 + 0.035 * (t * 2.2 + graine).sin();
    let bas = zone.center() + Vec2::new(0.0, zone.height() * 0.45 - saut);
    let miroir = if regard < 0.0 { -1.0 } else { 1.0 };
    let place = |q: [i16; 2]| -> Pos2 {
        let x = q[0] as f32 - centre.x;
        let y = q[1] as f32 - c[3]; // depuis les pieds
        let onde = (t * 3.0 + q[1] as f32 * 0.012 + graine).sin() * 6.0;
        Pos2::new(bas.x + (x + onde) * s * miroir / respire.sqrt(), bas.y + y * s * respire)
    };
    // ombre au sol
    p.add(Shape::ellipse_filled(zone.center() + Vec2::new(0.0, zone.height() * 0.46), Vec2::new(w * s * 0.4 * (1.0 - saut / zone.height()), 5.0), Color32::from_black_alpha(60)));
    for tr in &m.traits {
        let col = couleur(tr.c).lerp_to_gamma(ROUGE, rouge.clamp(0.0, 1.0) * 0.8);
        let ep = (tr.e as f32 * s).max(1.5);
        let pts: Vec<Pos2> = tr.pts.iter().map(|q| place(*q)).collect();
        if pts.len() == 1 {
            p.circle_filled(pts[0], ep / 2.0, col);
        } else {
            p.add(Shape::line(pts.clone(), Stroke::new(ep, col)));
            if ep > 3.0 {
                p.circle_filled(pts[0], ep / 2.0, col);
                p.circle_filled(pts[pts.len() - 1], ep / 2.0, col);
            }
        }
    }
    if m.yeux {
        let haut = c[1] + h * 0.3;
        let cligne = ((t + graine) % 4.0) < 0.12;
        for dx in [-0.13, 0.13] {
            let q = place([(centre.x + w * dx) as i16, haut as i16]);
            let r = (w.min(h) * s * 0.075).clamp(4.0, 30.0);
            if cligne {
                p.line_segment([q - Vec2::new(r, 0.0), q + Vec2::new(r, 0.0)], Stroke::new(2.0f32, Color32::BLACK));
            } else {
                p.circle_filled(q, r, Color32::WHITE);
                p.circle_stroke(q, r, Stroke::new(1.5f32, Color32::BLACK));
                p.circle_filled(q + Vec2::new(r * 0.4 * regard.signum(), r * 0.1), r * 0.5, Color32::BLACK);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// Combat
// ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Attaque,
    Special,
    Defense,
}

#[derive(Clone, Debug)]
pub struct Combattant {
    pub m: Monstre,
    pub f: Forces,
    pub pv: f32,
    pub recharge: u32,
    pub brulure: u32,
    pub racines: u32,
    pub cache: bool,
    pub bonus: f32,
    pub defend: bool,
}

impl Combattant {
    pub fn new(m: Monstre) -> Self {
        let f = m.forces();
        Combattant { pv: f.pv, f, m, recharge: 0, brulure: 0, racines: 0, cache: false, bonus: 1.0, defend: false }
    }
}

/// Ce qui se passe pendant un tour, pour l'animer : (qui agit, texte, dégâts reçus par l'autre, soin)
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub qui: usize,
    pub texte: String,
    pub degats: f32,
    pub soin: f32,
    pub special: bool,
}

pub struct Combat {
    pub c: [Combattant; 2],
    pub tour: u32,
    pub fini: Option<usize>,
}

impl Combat {
    pub fn new(a: Monstre, b: Monstre) -> Self {
        Combat { c: [Combattant::new(a), Combattant::new(b)], tour: 0, fini: None }
    }

    /// Choix de l'ordi.
    pub fn choix_ordi(&self, k: usize, r: &mut impl FnMut() -> f32) -> Action {
        let me = &self.c[k];
        if me.recharge == 0 && (me.f.element != Element::Eau || me.pv < me.f.pv * 0.6) && r() < 0.6 {
            Action::Special
        } else if me.pv < me.f.pv * 0.3 && r() < 0.3 {
            Action::Defense
        } else {
            Action::Attaque
        }
    }

    fn frapper(&mut self, k: usize, force: f32, r: &mut impl FnMut() -> f32) -> f32 {
        let (a, d) = (&self.c[k], &self.c[1 - k]);
        if d.cache {
            self.c[1 - k].cache = false;
            return 0.0;
        }
        let mult = a.f.element.contre(d.f.element);
        let mut dg = (a.f.attaque * a.bonus * force * (0.85 + r() * 0.3) * mult - d.f.defense * 0.45).max(3.0);
        if d.defend {
            dg *= 0.5;
        }
        self.c[1 - k].pv -= dg;
        dg
    }

    /// Joue un tour : chacun fait son action, le plus rapide d'abord.
    pub fn jouer(&mut self, actions: [Action; 2], r: &mut impl FnMut() -> f32) -> Vec<Moment> {
        let mut v = vec![];
        if self.fini.is_some() {
            return v;
        }
        self.tour += 1;
        for k in 0..2 {
            self.c[k].defend = actions[k] == Action::Defense;
        }
        let premier = if self.c[0].f.vitesse >= self.c[1].f.vitesse { 0 } else { 1 };
        for k in [premier, 1 - premier] {
            if self.c[k].pv <= 0.0 {
                continue;
            }
            let nom = self.c[k].m.nom.clone();
            let mut action = actions[k];
            if action == Action::Special && self.c[k].recharge > 0 {
                action = Action::Attaque;
            }
            let m = match action {
                Action::Defense => {
                    let s = self.c[k].f.pv * 0.05;
                    self.c[k].pv = (self.c[k].pv + s).min(self.c[k].f.pv);
                    Moment { qui: k, texte: format!("{nom} se protège."), degats: 0.0, soin: s, special: false }
                }
                Action::Attaque => {
                    let dg = self.frapper(k, 1.0, r);
                    let t = if dg == 0.0 { format!("{nom} attaque… dans le vide !") } else { format!("{nom} attaque : {dg:.0} dégâts.") };
                    Moment { qui: k, texte: t, degats: dg, soin: 0.0, special: false }
                }
                Action::Special => {
                    self.c[k].recharge = 3;
                    match self.c[k].f.element {
                        Element::Feu => {
                            let dg = self.frapper(k, 1.6, r);
                            if dg > 0.0 {
                                self.c[1 - k].brulure = 3;
                            }
                            Moment { qui: k, texte: format!("{nom} crache des flammes : {dg:.0} dégâts, et ça brûle !"), degats: dg, soin: 0.0, special: true }
                        }
                        Element::Eau => {
                            let s = self.c[k].f.pv * 0.3;
                            self.c[k].pv = (self.c[k].pv + s).min(self.c[k].f.pv);
                            Moment { qui: k, texte: format!("{nom} se soigne avec une vague (+{s:.0} PV)."), degats: 0.0, soin: s, special: true }
                        }
                        Element::Plante => {
                            self.c[k].racines = 4;
                            let dg = self.frapper(k, 0.6, r);
                            Moment { qui: k, texte: format!("{nom} plante ses racines et fouette : {dg:.0} dégâts."), degats: dg, soin: 0.0, special: true }
                        }
                        Element::Foudre => {
                            let a = self.frapper(k, 0.8, r);
                            let b = self.frapper(k, 0.8, r);
                            Moment { qui: k, texte: format!("{nom} lance deux éclairs : {:.0} dégâts.", a + b), degats: a + b, soin: 0.0, special: true }
                        }
                        Element::Ombre => {
                            self.c[k].cache = true;
                            let dg = self.frapper(k, 0.5, r);
                            Moment { qui: k, texte: format!("{nom} disparaît dans l'ombre ({dg:.0} dégâts)."), degats: dg, soin: 0.0, special: true }
                        }
                        Element::Neutre => {
                            self.c[k].bonus *= 1.3;
                            Moment { qui: k, texte: format!("{nom} pousse un cri de guerre : attaque +30 % !"), degats: 0.0, soin: 0.0, special: true }
                        }
                    }
                }
            };
            v.push(m);
            if self.c[1 - k].pv <= 0.0 {
                break;
            }
        }
        // effets qui durent
        for k in 0..2 {
            let c = &mut self.c[k];
            c.recharge = c.recharge.saturating_sub(1);
            if c.brulure > 0 && c.pv > 0.0 {
                c.brulure -= 1;
                let dg = c.f.pv * 0.06;
                c.pv -= dg;
                v.push(Moment { qui: 1 - k, texte: format!("{} brûle ({dg:.0}).", c.m.nom), degats: dg, soin: 0.0, special: false });
            }
            if c.racines > 0 && c.pv > 0.0 {
                c.racines -= 1;
                let s = c.f.pv * 0.08;
                c.pv = (c.pv + s).min(c.f.pv);
                v.push(Moment { qui: k, texte: format!("Les racines soignent {} (+{s:.0}).", c.m.nom), degats: 0.0, soin: s, special: false });
            }
        }
        for k in 0..2 {
            if self.c[k].pv <= 0.0 {
                self.c[k].pv = 0.0;
                self.fini = Some(1 - k);
            }
        }
        if self.tour > 60 && self.fini.is_none() {
            self.fini = Some(if self.c[0].pv / self.c[0].f.pv >= self.c[1].pv / self.c[1].f.pv { 0 } else { 1 });
        }
        v
    }
}

// ---------------------------------------------------------------------------------------------------
// L'outil
// ---------------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Collection {
    miens: Vec<Monstre>,
    amis: Vec<Monstre>,
}

#[derive(Clone, Copy, PartialEq)]
enum Onglet {
    Dessiner,
    Collection,
    Combat,
    Echanger,
}

/// Adversaire choisi : 0 = sauvage, 1..=n mes monstres, puis les amis.
pub struct MonstresDessines {
    col: Collection,
    onglet: Onglet,
    // dessin
    brouillon: Monstre,
    trait_en_cours: Option<Trait>,
    crayon: u8,
    epaisseur: u8,
    // combat
    moi: usize,
    adversaire: usize,
    combat: Option<Combat>,
    animation: Vec<(Moment, f32)>,
    affiche_pv: [f32; 2],
    journal: Vec<String>,
    // échange
    choisi: usize,
    code: String,
    msg: String,
    debut: Instant,
    dernier: Instant,
}

impl MonstresDessines {
    pub fn new() -> Self {
        MonstresDessines {
            col: charger("monstres_dessines"),
            onglet: Onglet::Dessiner,
            brouillon: Monstre::default(),
            trait_en_cours: None,
            crayon: 0,
            epaisseur: 8,
            moi: 0,
            adversaire: 0,
            combat: None,
            animation: vec![],
            affiche_pv: [1.0, 1.0],
            journal: vec![],
            choisi: 0,
            code: String::new(),
            msg: String::new(),
            debut: Instant::now(),
            dernier: Instant::now(),
        }
    }

    fn sauver(&self) {
        enregistrer("monstres_dessines", &self.col);
    }

    fn fiche(ui: &mut egui::Ui, m: &Monstre) {
        let f = m.forces();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(f.element.nom()).color(f.element.couleur()).strong());
            ui.label(format!("❤ {:.0} · ⚔ {:.0} · 🛡 {:.0} · 💨 {:.0}", f.pv, f.attaque, f.defense, f.vitesse));
        });
        ui.weak(format!("Spécial : {}", f.element.special()));
    }

    fn ui_dessiner(&mut self, ui: &mut egui::Ui, t: f32) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Nom :");
            ui.add(egui::TextEdit::singleline(&mut self.brouillon.nom).desired_width(140.0).hint_text("Mon monstre"));
            for (k, (nom, (r, g, b))) in PALETTE.iter().enumerate() {
                let c = Color32::from_rgb(*r, *g, *b);
                let (rr, p) = ui.allocate_painter(Vec2::splat(22.0), Sense::click());
                p.circle_filled(rr.rect.center(), 9.0, c);
                if self.crayon as usize == k {
                    p.circle_stroke(rr.rect.center(), 11.0, Stroke::new(2.0f32, OR));
                }
                if rr.on_hover_text(*nom).clicked() {
                    self.crayon = k as u8;
                }
            }
            if ui.available_size_before_wrap().x < 230.0 {
                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
            }
            ui.label("Épaisseur");
            ui.add(egui::Slider::new(&mut self.epaisseur, 2..=30).show_value(false));
            ui.checkbox(&mut self.brouillon.yeux, "👀 Yeux");
            if ui.add_enabled(!self.brouillon.traits.is_empty(), egui::Button::new("↶ Annuler")).clicked() {
                self.brouillon.traits.pop();
            }
            if ui.button("🗑 Effacer").clicked() {
                self.brouillon.traits.clear();
            }
        });
        ui.weak("Dessine ton monstre. Sa couleur principale donne son élément, les pointes son attaque, les traits épais et les formes fermées sa défense, et un petit monstre est rapide.");
        // téléphone : le monstre vivant passe sous la feuille de dessin
        let etroit = ui.available_width() < 600.0;
        let cote = (ui.available_height() - 60.0).min(ui.available_width() * if etroit { 1.0 } else { 0.55 }).max(220.0);
        ui.with_layout(if etroit { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Center) }, |ui| {
            let (r, p) = ui.allocate_painter(Vec2::splat(cote), Sense::drag());
            p.rect_filled(r.rect, 8.0, Color32::from_rgb(250, 248, 240));
            let vers = |q: Pos2| -> [i16; 2] {
                let v = (q - r.rect.min) / cote * 1000.0;
                [v.x.clamp(0.0, 1000.0) as i16, v.y.clamp(0.0, 1000.0) as i16]
            };
            if r.drag_started() {
                if let Some(q) = r.interact_pointer_pos() {
                    self.trait_en_cours = Some(Trait { c: self.crayon, e: self.epaisseur, pts: vec![vers(q)] });
                }
            }
            if let (Some(tr), Some(q)) = (&mut self.trait_en_cours, r.interact_pointer_pos()) {
                let n = vers(q);
                let d = tr.pts[tr.pts.len() - 1];
                if ((n[0] - d[0]) as f32).hypot((n[1] - d[1]) as f32) >= 7.0 {
                    tr.pts.push(n);
                }
            }
            if r.drag_stopped() {
                if let Some(tr) = self.trait_en_cours.take() {
                    self.brouillon.traits.push(tr);
                }
            }
            let ecran = |q: [i16; 2]| r.rect.min + Vec2::new(q[0] as f32, q[1] as f32) / 1000.0 * cote;
            for tr in self.brouillon.traits.iter().chain(self.trait_en_cours.iter()) {
                let pts: Vec<Pos2> = tr.pts.iter().map(|q| ecran(*q)).collect();
                let ep = tr.e as f32 / 1000.0 * cote;
                if pts.len() == 1 {
                    p.circle_filled(pts[0], ep / 2.0, couleur(tr.c));
                } else {
                    p.add(Shape::line(pts.clone(), Stroke::new(ep, couleur(tr.c))));
                    p.circle_filled(pts[0], ep / 2.0, couleur(tr.c));
                    p.circle_filled(pts[pts.len() - 1], ep / 2.0, couleur(tr.c));
                }
            }
            if self.brouillon.traits.is_empty() && self.trait_en_cours.is_none() {
                p.text(r.rect.center(), Align2::CENTER_CENTER, "Dessine ici ✏", FontId::proportional(22.0), Color32::GRAY);
            }
            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width());
                if self.brouillon.traits.is_empty() {
                    ui.label("Quand tu as fini, il prendra vie ici.");
                    return;
                }
                let (zr, zp) = ui.allocate_painter(Vec2::new(ui.available_width().min(320.0), cote * 0.55), Sense::hover());
                zp.rect_filled(zr.rect, 8.0, Color32::from_rgb(60, 70, 90));
                dessiner(&zp, &self.brouillon, zr.rect.shrink(12.0), t, (t * 0.4).sin(), true, 0.0, 0.0);
                MonstresDessines::fiche(ui, &self.brouillon);
                if ui.button(RichText::new("✨ Donner vie !").size(18.0).strong()).clicked() {
                    let mut m = std::mem::take(&mut self.brouillon);
                    if m.nom.trim().is_empty() {
                        m.nom = format!("Monstre n°{}", self.col.miens.len() + 1);
                    }
                    self.msg = format!("{} est né ! Va le voir dans ta collection.", m.nom);
                    self.col.miens.push(m);
                    self.sauver();
                    self.brouillon = Monstre::default();
                }
            });
        });
    }

    fn ui_collection(&mut self, ui: &mut egui::Ui, t: f32) {
        if self.col.miens.is_empty() && self.col.amis.is_empty() {
            ui.label("Pas encore de monstre : dessine le premier !");
            return;
        }
        let mut supprimer = None;
        let mut combattre = None;
        let mut partager = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, m) in self.col.miens.iter().chain(self.col.amis.iter()).enumerate() {
                    let ami = k >= self.col.miens.len();
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(230.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("{} · niv. {}{}", m.nom, m.niveau, if ami { " · ami" } else { "" })).strong());
                            let (zr, zp) = ui.allocate_painter(Vec2::new(220.0, 140.0), Sense::hover());
                            zp.rect_filled(zr.rect, 6.0, Color32::from_rgb(60, 70, 90));
                            dessiner(&zp, m, zr.rect.shrink(8.0), t, (t * 0.3 + k as f32).sin(), false, 0.0, k as f32 * 1.3);
                            MonstresDessines::fiche(ui, m);
                            if !ami {
                                ui.weak(format!("{} victoire(s), {} défaite(s) · xp {}/100", m.victoires, m.defaites, m.xp));
                            }
                            ui.horizontal(|ui| {
                                if !ami && ui.small_button("⚔ Combattre").clicked() {
                                    combattre = Some(k);
                                }
                                if !ami && ui.small_button("🔗 Partager").clicked() {
                                    partager = Some(k);
                                }
                                if ui.small_button("🗑").clicked() {
                                    supprimer = Some(k);
                                }
                            });
                        });
                    });
                }
            });
        });
        if let Some(k) = combattre {
            self.moi = k;
            self.onglet = Onglet::Combat;
        }
        if let Some(k) = partager {
            self.choisi = k;
            self.onglet = Onglet::Echanger;
        }
        if let Some(k) = supprimer {
            if k < self.col.miens.len() {
                self.col.miens.remove(k);
            } else {
                self.col.amis.remove(k - self.col.miens.len());
            }
            self.moi = 0;
            self.adversaire = 0;
            self.sauver();
        }
    }

    fn nom_adversaire(&self, k: usize) -> String {
        if k == 0 {
            "🌿 Un monstre sauvage".into()
        } else if k <= self.col.miens.len() {
            format!("🖍 {} (à toi)", self.col.miens[k - 1].nom)
        } else {
            self.col.amis.get(k - 1 - self.col.miens.len()).map(|m| format!("🤝 {} (ami)", m.nom)).unwrap_or_default()
        }
    }

    fn ui_combat(&mut self, ui: &mut egui::Ui, t: f32, dt: f32) {
        if self.col.miens.is_empty() {
            ui.label("Il te faut au moins un monstre : dessine-le dans l'onglet ✏ Dessiner.");
            return;
        }
        self.moi = self.moi.min(self.col.miens.len() - 1);
        let total = 1 + self.col.miens.len() + self.col.amis.len();
        self.adversaire = self.adversaire.min(total - 1);
        if self.combat.is_none() {
            ui.horizontal_wrapped(|ui| {
                ui.label("Ton monstre :");
                egui::ComboBox::from_id_salt("monstre_moi").selected_text(self.col.miens[self.moi].nom.clone()).show_ui(ui, |ui| {
                    for (k, m) in self.col.miens.iter().enumerate() {
                        ui.selectable_value(&mut self.moi, k, format!("{} (niv. {})", m.nom, m.niveau));
                    }
                });
                ui.label("contre");
                egui::ComboBox::from_id_salt("monstre_adv").selected_text(self.nom_adversaire(self.adversaire)).show_ui(ui, |ui| {
                    for k in 0..total {
                        let n = self.nom_adversaire(k);
                        ui.selectable_value(&mut self.adversaire, k, n);
                    }
                });
                if ui.button(RichText::new("⚔ Combat !").strong()).clicked() {
                    let a = self.col.miens[self.moi].clone();
                    let b = if self.adversaire == 0 {
                        sauvage((a.niveau + hasard(3) as u32).saturating_sub(1).max(1))
                    } else if self.adversaire <= self.col.miens.len() {
                        self.col.miens[self.adversaire - 1].clone()
                    } else {
                        self.col.amis[self.adversaire - 1 - self.col.miens.len()].clone()
                    };
                    self.combat = Some(Combat::new(a, b));
                    self.affiche_pv = [1.0, 1.0];
                    self.animation.clear();
                    self.journal = vec!["Le combat commence !".into()];
                }
            });
            ui.weak("Chaque tour, choisis : attaquer, utiliser le pouvoir de ton élément (tous les 3 tours) ou te protéger. Le feu bat la plante, la plante bat l'eau, l'eau bat le feu, la foudre bat l'eau.");
            return;
        }
        // animation du tour en cours
        if let Some((_, reste)) = self.animation.first_mut() {
            *reste -= dt;
            if *reste <= 0.0 {
                let (m, _) = self.animation.remove(0);
                self.journal.push(m.texte);
            }
        }
        let anime = self.animation.first().map(|(m, r)| (m.clone(), *r));
        let cb = self.combat.as_mut().unwrap();
        // les barres de vie rattrapent la vraie valeur quand l'animation est finie
        for k in 0..2 {
            let vrai = cb.c[k].pv / cb.c[k].f.pv;
            if self.animation.is_empty() {
                self.affiche_pv[k] += (vrai - self.affiche_pv[k]) * (dt * 5.0).min(1.0);
            }
        }
        let lb = ((ui.available_width() - 70.0) / 2.0).min(220.0);
        ui.horizontal(|ui| {
            for k in 0..2 {
                let c = &cb.c[k];
                ui.vertical(|ui| {
                    ui.set_max_width(lb);
                    ui.label(RichText::new(format!("{} · niv. {} · {}", c.m.nom, c.m.niveau, c.f.element.nom())).strong().color(if k == 0 { Color32::from_rgb(120, 180, 255) } else { Color32::from_rgb(255, 150, 130) }));
                    let (r, p) = ui.allocate_painter(Vec2::new(lb, 14.0), Sense::hover());
                    p.rect_filled(r.rect, 4.0, Color32::from_black_alpha(120));
                    let v = self.affiche_pv[k].clamp(0.0, 1.0);
                    p.rect_filled(Rect::from_min_size(r.rect.min, Vec2::new(lb * v, 14.0)), 4.0, if v > 0.5 { VERT } else if v > 0.2 { OR } else { ROUGE });
                    let mut etats = vec![];
                    if c.brulure > 0 {
                        etats.push("🔥 brûle");
                    }
                    if c.racines > 0 {
                        etats.push("🌱 racines");
                    }
                    if c.cache {
                        etats.push("🌑 caché");
                    }
                    if c.recharge > 0 {
                        etats.push("⏳ pouvoir en recharge");
                    }
                    ui.weak(format!("{:.0} / {:.0} PV  {}", c.pv.max(0.0), c.f.pv, etats.join(" · ")));
                });
                ui.add_space(30.0);
            }
        });
        let pret = self.animation.is_empty() && cb.fini.is_none();
        let txt = format!("✨ {}", cb.c[0].f.element.special());
        let pouvoir = cb.c[0].recharge == 0;
        let mut action = None;
        let mut quitter = false;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(pret, egui::Button::new(RichText::new("⚔ Attaque").size(16.0))).clicked() {
                action = Some(Action::Attaque);
            }
            if ui.add_enabled(pret && pouvoir, egui::Button::new(RichText::new(txt).size(16.0))).clicked() {
                action = Some(Action::Special);
            }
            if ui.add_enabled(pret, egui::Button::new(RichText::new("🛡 Se protéger").size(16.0))).clicked() {
                action = Some(Action::Defense);
            }
            if ui.button("🏳 Quitter le combat").clicked() {
                quitter = true;
            }
        });
        if quitter {
            self.combat = None;
            self.animation.clear();
            return;
        }
        let Some(cb) = self.combat.as_mut() else { return };
        if let Some(a) = action {
            let b = cb.choix_ordi(1, &mut alea);
            let moments = cb.jouer([a, b], &mut alea);
            self.animation = moments.into_iter().map(|m| (m, 1.0)).collect();
            if let Some(g) = cb.fini {
                // récompense, une fois l'animation finie (on l'écrit tout de suite dans la collection)
                let m = &mut self.col.miens[self.moi];
                let adv = cb.c[1].m.niveau;
                if g == 0 {
                    m.victoires += 1;
                    let monte = m.gagner_xp(30 + adv.saturating_sub(m.niveau) * 10);
                    self.animation.push((Moment { qui: 0, texte: format!("🏆 {} gagne !{}", m.nom, if monte { format!(" Il passe au niveau {} !", m.niveau) } else { String::new() }), degats: 0.0, soin: 0.0, special: false }, 2.0));
                } else {
                    m.defaites += 1;
                    m.gagner_xp(10);
                    self.animation.push((Moment { qui: 1, texte: format!("{} a perdu… il s'entraîne et revient plus fort.", m.nom), degats: 0.0, soin: 0.0, special: false }, 2.0));
                }
                enregistrer("monstres_dessines", &self.col);
            }
        }
        // arène
        let dispo = Vec2::new(ui.available_width(), (ui.available_height() - 90.0).max(220.0));
        let (r, p) = ui.allocate_painter(dispo, Sense::hover());
        p.rect_filled(r.rect, 8.0, Color32::from_rgb(130, 180, 230));
        let sol = r.rect.top() + r.rect.height() * 0.72;
        p.rect_filled(Rect::from_min_max(Pos2::new(r.rect.left(), sol), r.rect.max), 8.0, Color32::from_rgb(110, 170, 90));
        let taille = Vec2::new(dispo.x * 0.32, dispo.y * 0.6);
        for k in 0..2 {
            let mut centre = Pos2::new(r.rect.left() + dispo.x * if k == 0 { 0.25 } else { 0.75 }, sol - taille.y * 0.45);
            let mut rouge = 0.0;
            if let Some((m, reste)) = &anime {
                let f = 1.0 - reste; // 0 → 1 pendant le moment
                if m.qui == k && (m.degats > 0.0 || m.special) {
                    let elan = (f * std::f32::consts::PI).sin();
                    centre.x += elan * dispo.x * 0.12 * if k == 0 { 1.0 } else { -1.0 };
                }
                if m.qui != k && m.degats > 0.0 && f > 0.4 {
                    rouge = 1.0 - (f - 0.4) / 0.6;
                    centre.x += (f * 60.0).sin() * 6.0 * rouge;
                }
            }
            let c = &cb.c[k];
            if c.pv <= 0.0 && self.animation.len() <= 1 {
                p.text(centre, Align2::CENTER_CENTER, "💫", FontId::proportional(40.0), Color32::WHITE);
                continue;
            }
            let pale = c.cache;
            let zone = Rect::from_center_size(centre, taille);
            dessiner(&p, &c.m, zone, t, if k == 0 { 1.0 } else { -1.0 }, false, rouge, k as f32 * 2.0);
            if pale {
                p.rect_filled(zone, 8.0, Color32::from_rgba_unmultiplied(60, 30, 90, 90));
            }
        }
        // effets de l'élément
        if let Some((m, reste)) = &anime {
            if m.special {
                let el = cb.c[m.qui].f.element;
                let f = 1.0 - reste;
                let de = Pos2::new(r.rect.left() + dispo.x * if m.qui == 0 { 0.3 } else { 0.7 }, sol - taille.y * 0.5);
                let vers = Pos2::new(r.rect.left() + dispo.x * if m.qui == 0 { 0.75 } else { 0.25 }, sol - taille.y * 0.5);
                for i in 0..14 {
                    let g = (f * 1.4 - i as f32 * 0.04).clamp(0.0, 1.0);
                    let q = match el {
                        Element::Eau | Element::Plante | Element::Neutre => de + Vec2::new((i as f32 * 0.9).cos(), (i as f32 * 0.9).sin()) * (30.0 + g * 60.0),
                        _ => de + (vers - de) * g + Vec2::new(0.0, (i as f32 * 2.1 + t * 10.0).sin() * 14.0),
                    };
                    let col = el.couleur();
                    match el {
                        Element::Foudre => {
                            p.line_segment([q, q + Vec2::new(10.0, 14.0)], Stroke::new(3.0f32, col));
                        }
                        _ => {
                            p.circle_filled(q, 6.0 + (i % 3) as f32 * 3.0, col.gamma_multiply(1.0 - g * 0.5));
                        }
                    }
                }
            }
            if m.degats > 0.0 {
                let qui = 1 - m.qui;
                let q = Pos2::new(r.rect.left() + dispo.x * if qui == 0 { 0.25 } else { 0.75 }, sol - taille.y * (0.9 + (1.0 - reste) * 0.15));
                p.text(q, Align2::CENTER_CENTER, format!("-{:.0}", m.degats), FontId::proportional(30.0), ROUGE);
            }
            if m.soin > 0.0 {
                let q = Pos2::new(r.rect.left() + dispo.x * if m.qui == 0 { 0.25 } else { 0.75 }, sol - taille.y * (0.9 + (1.0 - reste) * 0.15));
                p.text(q, Align2::CENTER_CENTER, format!("+{:.0}", m.soin), FontId::proportional(30.0), VERT);
            }
            p.text(r.rect.center_top() + Vec2::new(0.0, 16.0), Align2::CENTER_TOP, &m.texte, FontId::proportional(18.0), Color32::BLACK);
        }
        if cb.fini.is_some() && self.animation.is_empty() {
            let g = cb.fini.unwrap();
            p.text(r.rect.center(), Align2::CENTER_CENTER, if g == 0 { "Victoire ! 🏆" } else { "Défaite…" }, FontId::proportional(40.0), if g == 0 { OR } else { Color32::WHITE });
            if ui.button("↺ Nouveau combat").clicked() {
                self.combat = None;
            }
        }
        for l in self.journal.iter().rev().take(3) {
            ui.weak(l);
        }
    }

    fn ui_echanger(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Donner un monstre à un ami").strong());
        if self.col.miens.is_empty() {
            ui.weak("Dessine d'abord un monstre.");
        } else {
            self.choisi = self.choisi.min(self.col.miens.len() - 1);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("monstre_partage").selected_text(self.col.miens[self.choisi].nom.clone()).show_ui(ui, |ui| {
                    for (k, m) in self.col.miens.iter().enumerate() {
                        ui.selectable_value(&mut self.choisi, k, m.nom.clone());
                    }
                });
                if ui.button("📋 Copier son code").clicked() {
                    ui.ctx().copy_text(self.col.miens[self.choisi].code());
                    self.msg = "Code copié : envoie-le à ton ami (Discord, message…). Il le colle dans Outils pour combattre ton monstre.".into();
                }
            });
            let code = self.col.miens[self.choisi].code();
            ui.weak(format!("{} caractères", code.len()));
        }
        ui.add_space(12.0);
        ui.label(RichText::new("Recevoir le monstre d'un ami").strong());
        ui.add(egui::TextEdit::multiline(&mut self.code).desired_rows(3).desired_width(f32::INFINITY).hint_text("Colle ici le code qui commence par MONSTRE:"));
        if ui.button("➕ Ajouter à mes adversaires").clicked() {
            match Monstre::depuis_code(&self.code) {
                Some(m) if !m.traits.is_empty() => {
                    self.msg = format!("{} (niveau {}) a rejoint tes adversaires !", m.nom, m.niveau);
                    self.col.amis.push(m);
                    self.code.clear();
                    self.sauver();
                }
                _ => self.msg = "Ce code ne marche pas : vérifie qu'il est complet.".into(),
            }
        }
    }
}

impl Outil for MonstresDessines {
    fn nom(&self) -> &'static str {
        "🖍 Monstres dessinés"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = self.dernier.elapsed().as_secs_f32().min(0.05);
        self.dernier = Instant::now();
        let t = self.debut.elapsed().as_secs_f32();
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        ui.horizontal_wrapped(|ui| {
            for (o, n) in [(Onglet::Dessiner, "✏ Dessiner"), (Onglet::Collection, "🐾 Ma collection"), (Onglet::Combat, "⚔ Combat"), (Onglet::Echanger, "🔗 Échanger")] {
                if ui.selectable_label(self.onglet == o, RichText::new(n).size(16.0)).clicked() {
                    self.onglet = o;
                    self.msg.clear();
                }
            }
            ui.weak(format!("· {} monstre(s)", self.col.miens.len()));
        });
        if !self.msg.is_empty() {
            ui.label(RichText::new(&self.msg).color(VERT));
        }
        match self.onglet {
            Onglet::Dessiner => self.ui_dessiner(ui, t),
            Onglet::Collection => self.ui_collection(ui, t),
            Onglet::Combat => self.ui_combat(ui, t, dt),
            Onglet::Echanger => self.ui_echanger(ui),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rond(c: u8, e: u8, r: f32, piques: bool) -> Trait {
        let mut pts = vec![];
        for k in 0..=80 {
            let a = k as f32 / 80.0 * TAU;
            let rr = if piques && k % 4 == 2 { r * 1.5 } else { r };
            pts.push([(500.0 + a.cos() * rr) as i16, (500.0 + a.sin() * rr) as i16]);
        }
        Trait { c, e, pts }
    }

    #[test]
    fn forces_du_dessin() {
        let rouge = Monstre { nom: "A".into(), traits: vec![rond(1, 6, 300.0, true)], ..Default::default() };
        let bleu = Monstre { nom: "B".into(), traits: vec![rond(5, 20, 300.0, false)], ..Default::default() };
        let (fa, fb) = (rouge.forces(), bleu.forces());
        assert_eq!(fa.element, Element::Feu);
        assert_eq!(fb.element, Element::Eau);
        assert!(fa.pointes > 10, "{fa:?}");
        assert!(fa.attaque > fb.attaque);
        assert!(fb.defense > fa.defense);
        assert_eq!(fb.fermees, 1);
        // même budget : gribouiller plus ne rend pas plus fort
        assert!((fa.attaque + fa.defense + fa.vitesse - (fb.attaque + fb.defense + fb.vitesse)).abs() < 0.1);
        let petit = Monstre { traits: vec![rond(5, 20, 60.0, false)], ..Default::default() };
        assert!(petit.forces().vitesse > fb.vitesse);
        let mut grand = bleu.clone();
        grand.niveau = 5;
        assert!(grand.forces().pv > fb.pv);
        assert_eq!(Element::Eau.contre(Element::Feu), 1.5);
        assert_eq!(Element::Feu.contre(Element::Eau), 0.7);
    }

    #[test]
    fn code_aller_retour() {
        let mut m = sauvage(4);
        m.nom = "Gloubi éé".into();
        m.traits.push(Trait { c: 3, e: 12, pts: vec![[0, 0], [1000, 1000], [3, 990]] });
        let c = m.code();
        assert!(c.starts_with("MONSTRE:"));
        let r = Monstre::depuis_code(&c).unwrap();
        assert_eq!(r.nom, m.nom);
        assert_eq!(r.niveau, 4);
        assert_eq!(r.traits.len(), m.traits.len());
        // les points d'origine sont tous retrouvés (des points intermédiaires peuvent s'ajouter)
        for (a, b) in m.traits.iter().zip(r.traits.iter()) {
            assert_eq!(a.c, b.c);
            for p in &a.pts {
                assert!(b.pts.contains(p), "{p:?}");
            }
        }
        assert!(Monstre::depuis_code("MONSTRE:abc").is_none());
        assert!(Monstre::depuis_code("n'importe quoi").is_none());
    }

    #[test]
    fn combat_se_termine() {
        for _ in 0..20 {
            let mut c = Combat::new(sauvage(3), sauvage(3));
            let mut n = 0;
            while c.fini.is_none() && n < 100 {
                let a = c.choix_ordi(0, &mut alea);
                let b = c.choix_ordi(1, &mut alea);
                let m = c.jouer([a, b], &mut alea);
                assert!(!m.is_empty() || c.fini.is_some());
                n += 1;
            }
            assert!(c.fini.is_some());
            assert!(c.c.iter().all(|x| x.pv >= 0.0 && x.pv <= x.f.pv));
        }
        // un monstre bien plus fort gagne presque toujours
        let mut gagne = 0;
        for _ in 0..30 {
            let mut fort = sauvage(15);
            fort.nom = "Fort".into();
            let mut c = Combat::new(fort, sauvage(1));
            while c.fini.is_none() {
                c.jouer([Action::Attaque, Action::Attaque], &mut alea);
            }
            gagne += (c.fini == Some(0)) as u32;
        }
        assert!(gagne >= 25, "{gagne}/30");
    }

    #[test]
    fn niveaux() {
        let mut m = Monstre::default();
        assert!(!m.gagner_xp(50));
        assert!(m.gagner_xp(60));
        assert_eq!((m.niveau, m.xp), (2, 10));
        m.gagner_xp(10_000);
        assert_eq!(m.niveau, 20);
    }
}
