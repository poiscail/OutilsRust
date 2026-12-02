//! Salle des casse-têtes, jeux 3 : nœuds à démêler, mots croisés en anglais, solitaire, embouteillage, compte 24,
//! dessin d'une seule traite, sudoku samouraï, jeu des trios, différences, glissades sur la glace.
use crate::arcade::*;
use crate::casse1::{bravo, cadre, case_sous};
use eframe::egui::Color32;
use std::collections::{HashSet, VecDeque};

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🕸 Nœuds à démêler", aide: "Glisse les points pour qu'aucun trait n'en croise un autre.", creer: || Box::new(Noeuds::new()) },
        Def { nom: "🇬🇧 Mots croisés en anglais", aide: "Les indices sont en français, les réponses en anglais. Clique une case, tape les lettres. Clic sur la même case : change de sens.", creer: || Box::new(MotsCroises::new()) },
        Def { nom: "⚪ Solitaire", aide: "Saute par-dessus une bille vers un trou vide pour l'enlever. Clique la bille puis le trou. Il ne doit en rester qu'une.", creer: || Box::new(Solitaire::new()) },
        Def { nom: "🚗 Embouteillage", aide: "Fais glisser les voitures dans leur sens pour sortir la voiture rouge à droite.", creer: || Box::new(Embouteillage::new()) },
        Def { nom: "🎯 Compte 24", aide: "Combine les 4 nombres avec + − × ÷ pour faire 24. Clique un nombre, une opération, puis un autre nombre.", creer: || Box::new(Compte24::new()) },
        Def { nom: "✏ D'une seule traite", aide: "Passe sur tous les traits sans lever le crayon et sans repasser. Clique les points un par un.", creer: || Box::new(Traite::new()) },
        Def { nom: "🗾 Sudoku samouraï", aide: "5 sudokus qui se chevauchent. Clique une case puis tape un chiffre (ou le pavé). 0 ou Retour : effacer.", creer: || Box::new(Samourai::new()) },
        Def { nom: "🃏 Trios", aide: "Trouve 3 cartes où chaque caractéristique (nombre, forme, couleur, remplissage) est soit pareille partout, soit différente partout.", creer: || Box::new(Trios::new()) },
        Def { nom: "🔍 Les différences", aide: "Trouve les 5 différences entre les deux images. Clique sur l'une ou l'autre.", creer: || Box::new(Differences::new()) },
        Def { nom: "🧊 Glissades sur la glace", aide: "Sur la glace, le pingouin glisse jusqu'au prochain rocher. Amène-le au drapeau. Flèches ou ZQSD.", creer: || Box::new(Glace::new()) },
    ]
}

fn melanger<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, de(i + 1));
    }
}

fn se_croisent(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
    let o = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let (d1, d2, d3, d4) = (o(c, d, a), o(c, d, b), o(a, b, c), o(a, b, d));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

// ---------------- Nœuds à démêler ----------------

pub struct Noeuds {
    pts: Vec<(f32, f32)>,
    aretes: Vec<(usize, usize)>,
    tenu: Option<usize>,
    niveau: usize,
    gagne: bool,
}

impl Noeuds {
    pub fn new() -> Self {
        let mut n = Noeuds { pts: vec![], aretes: vec![], tenu: None, niveau: 1, gagne: false };
        n.generer();
        n
    }
    fn generer(&mut self) {
        // des droites au hasard : leurs croisements donnent un dessin qu'on peut toujours démêler
        let k = (3 + self.niveau).min(9);
        let droites: Vec<(f32, f32, f32)> = (0..k).map(|_| {
            let a = rnd() * std::f32::consts::PI;
            (a.cos(), a.sin(), entre(-0.5, 0.5))
        }).collect();
        let mut pts: Vec<(f32, f32)> = vec![];
        let mut sur: Vec<Vec<(f32, usize)>> = vec![vec![]; k];
        for i in 0..k {
            for j in i + 1..k {
                let (a1, b1, c1) = droites[i];
                let (a2, b2, c2) = droites[j];
                let det = a1 * b2 - a2 * b1;
                if det.abs() < 1e-3 {
                    continue;
                }
                let x = (c1 * b2 - c2 * b1) / det;
                let y = (a1 * c2 - a2 * c1) / det;
                let id = pts.len();
                pts.push((x, y));
                sur[i].push((x * -b1 + y * a1, id));
                sur[j].push((x * -b2 + y * a2, id));
            }
        }
        let mut aretes = vec![];
        for s in &mut sur {
            s.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in s.windows(2) {
                aretes.push((w[0].1, w[1].1));
            }
        }
        // on mélange les points sur un cercle
        let n = pts.len();
        let mut ordre: Vec<usize> = (0..n).collect();
        melanger(&mut ordre);
        for (i, &p) in ordre.iter().enumerate() {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            pts[p] = (320.0 + a.cos() * 170.0, 205.0 + a.sin() * 170.0);
        }
        self.pts = pts;
        self.aretes = aretes;
        self.gagne = false;
        if self.croisements() == 0 {
            self.generer();
        }
    }
    fn croisements(&self) -> usize {
        let mut n = 0;
        for (i, &(a, b)) in self.aretes.iter().enumerate() {
            for &(c, d) in &self.aretes[i + 1..] {
                if a == c || a == d || b == c || b == d {
                    continue;
                }
                if se_croisent(self.pts[a], self.pts[b], self.pts[c], self.pts[d]) {
                    n += 1;
                }
            }
        }
        n
    }
}

impl Jeu for Noeuds {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.niveau += 1;
                self.generer();
            }
            return;
        }
        let Some(s) = e.souris else { return };
        if e.clic {
            self.tenu = (0..self.pts.len()).min_by(|&a, &b| dist((s.x, s.y), self.pts[a]).total_cmp(&dist((s.x, s.y), self.pts[b]))).filter(|&i| dist((s.x, s.y), self.pts[i]) < 20.0);
        }
        if let Some(i) = self.tenu {
            if e.tenu {
                self.pts[i] = (s.x.clamp(10.0, L - 10.0), s.y.clamp(30.0, H - 10.0));
            }
        }
        if e.lache && self.tenu.take().is_some() && self.croisements() == 0 {
            self.gagne = true;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(24, 28, 40));
        for (i, &(a, b)) in self.aretes.iter().enumerate() {
            let croise = self.aretes.iter().enumerate().any(|(j, &(c, d))| j != i && a != c && a != d && b != c && b != d && se_croisent(self.pts[a], self.pts[b], self.pts[c], self.pts[d]));
            let (p, q) = (self.pts[a], self.pts[b]);
            t.trait_(p.0, p.1, q.0, q.1, 2.5, if croise { rgb(240, 100, 90) } else { rgb(120, 220, 140) });
        }
        for (i, &(x, y)) in self.pts.iter().enumerate() {
            t.rond(x, y, if self.tenu == Some(i) { 10.0 } else { 8.0 }, rgb(250, 220, 120));
        }
        t.texte(320.0, 14.0, &format!("Niveau {} · {} croisement(s)", self.niveau, self.croisements()), 15.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Tout est démêlé ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Mots croisés en anglais ----------------

const VOCABULAIRE: [(&str, &str); 80] = [
    ("CAT", "Chat"), ("DOG", "Chien"), ("HOUSE", "Maison"), ("TREE", "Arbre"), ("WATER", "Eau"), ("APPLE", "Pomme"), ("BREAD", "Pain"),
    ("CHEESE", "Fromage"), ("BOOK", "Livre"), ("SCHOOL", "École"), ("TABLE", "Table"), ("CHAIR", "Chaise"), ("WINDOW", "Fenêtre"),
    ("DOOR", "Porte"), ("GREEN", "Vert"), ("RED", "Rouge"), ("BLUE", "Bleu"), ("YELLOW", "Jaune"), ("BLACK", "Noir"), ("WHITE", "Blanc"),
    ("SUN", "Soleil"), ("MOON", "Lune"), ("STAR", "Étoile"), ("RAIN", "Pluie"), ("SNOW", "Neige"), ("WIND", "Vent"), ("CLOUD", "Nuage"),
    ("HORSE", "Cheval"), ("MOUSE", "Souris"), ("BIRD", "Oiseau"), ("FISH", "Poisson"), ("COW", "Vache"), ("SHEEP", "Mouton"), ("PIG", "Cochon"),
    ("HAND", "Main"), ("FOOT", "Pied"), ("HEAD", "Tête"), ("EYE", "Œil"), ("EAR", "Oreille"), ("NOSE", "Nez"), ("MOUTH", "Bouche"),
    ("MOTHER", "Mère"), ("FATHER", "Père"), ("SISTER", "Sœur"), ("BROTHER", "Frère"), ("FRIEND", "Ami"), ("CHILD", "Enfant"),
    ("CAR", "Voiture"), ("TRAIN", "Train"), ("BOAT", "Bateau"), ("PLANE", "Avion"), ("ROAD", "Route"), ("CITY", "Ville"), ("RIVER", "Rivière"),
    ("SEA", "Mer"), ("BEACH", "Plage"), ("MOUNTAIN", "Montagne"), ("FOREST", "Forêt"), ("FLOWER", "Fleur"), ("GARDEN", "Jardin"),
    ("KITCHEN", "Cuisine"), ("BED", "Lit"), ("CLOCK", "Horloge"), ("PHONE", "Téléphone"), ("MONEY", "Argent"), ("SHOP", "Magasin"),
    ("NIGHT", "Nuit"), ("DAY", "Jour"), ("WEEK", "Semaine"), ("YEAR", "Année"), ("SUMMER", "Été"), ("WINTER", "Hiver"), ("HAPPY", "Heureux"),
    ("SMALL", "Petit"), ("BIG", "Grand"), ("HOT", "Chaud"), ("COLD", "Froid"), ("EGG", "Œuf"), ("MILK", "Lait"), ("SUGAR", "Sucre"),
];

const MC: usize = 13;

struct Pose {
    x: usize,
    y: usize,
    hor: bool,
    mot: &'static str,
    indice: &'static str,
    num: usize,
}

pub struct MotsCroises {
    sol: [[u8; MC]; MC],
    jeu: [[u8; MC]; MC],
    poses: Vec<Pose>,
    curseur: (usize, usize),
    hor: bool,
    gagne: bool,
    resolus: i64,
}

impl MotsCroises {
    pub fn new() -> Self {
        let mut m = MotsCroises { sol: [[0; MC]; MC], jeu: [[0; MC]; MC], poses: vec![], curseur: (0, 0), hor: true, gagne: false, resolus: 0 };
        m.generer();
        m
    }
    fn peut(g: &[[u8; MC]; MC], mot: &[u8], x: i32, y: i32, hor: bool) -> Option<usize> {
        let (dx, dy) = if hor { (1, 0) } else { (0, 1) };
        let n = mot.len() as i32;
        let lire = |x: i32, y: i32| if x < 0 || y < 0 || x >= MC as i32 || y >= MC as i32 { Some(0) } else { Some(g[y as usize][x as usize]) };
        if x < 0 || y < 0 || x + dx * (n - 1) >= MC as i32 || y + dy * (n - 1) >= MC as i32 {
            return None;
        }
        if lire(x - dx, y - dy) != Some(0) || lire(x + dx * n, y + dy * n) != Some(0) {
            return None;
        }
        let mut croisements = 0;
        for i in 0..n {
            let (cx, cy) = (x + dx * i, y + dy * i);
            let c = g[cy as usize][cx as usize];
            if c == mot[i as usize] {
                croisements += 1;
            } else if c != 0 {
                return None;
            } else if lire(cx + dy, cy + dx) != Some(0) || lire(cx - dy, cy - dx) != Some(0) {
                // case vide : pas de voisin sur les côtés
                return None;
            }
        }
        Some(croisements)
    }
    fn generer(&mut self) {
        let mut mots: Vec<(&'static str, &'static str)> = VOCABULAIRE.to_vec();
        melanger(&mut mots);
        let mut g = [[0u8; MC]; MC];
        let mut poses: Vec<(usize, usize, bool, &'static str, &'static str)> = vec![];
        let (m0, i0) = mots[0];
        let x0 = (MC - m0.len()) / 2;
        for (i, c) in m0.bytes().enumerate() {
            g[MC / 2][x0 + i] = c;
        }
        poses.push((x0, MC / 2, true, m0, i0));
        for &(m, ind) in &mots[1..] {
            if poses.len() >= 9 {
                break;
            }
            let b = m.as_bytes();
            let mut choix = vec![];
            for y in 0..MC as i32 {
                for x in 0..MC as i32 {
                    for hor in [true, false] {
                        if let Some(c) = Self::peut(&g, b, x, y, hor) {
                            if c > 0 {
                                choix.push((x, y, hor));
                            }
                        }
                    }
                }
            }
            if choix.is_empty() {
                continue;
            }
            let (x, y, hor) = choix[de(choix.len())];
            for (i, c) in b.iter().enumerate() {
                let (cx, cy) = if hor { (x as usize + i, y as usize) } else { (x as usize, y as usize + i) };
                g[cy][cx] = *c;
            }
            poses.push((x as usize, y as usize, hor, m, ind));
        }
        if poses.len() < 6 {
            return self.generer();
        }
        // numérotation dans l'ordre de lecture
        poses.sort_by_key(|p| (p.1, p.0));
        let mut num = 0;
        let mut dernier = (usize::MAX, usize::MAX);
        self.poses = poses.into_iter().map(|(x, y, hor, mot, indice)| {
            if (x, y) != dernier {
                num += 1;
                dernier = (x, y);
            }
            Pose { x, y, hor, mot, indice, num }
        }).collect();
        self.sol = g;
        self.jeu = [[0; MC]; MC];
        self.curseur = (self.poses[0].x, self.poses[0].y);
        self.hor = self.poses[0].hor;
        self.gagne = false;
    }
}

impl Jeu for MotsCroises {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        let (ox, oy, c) = cadre(MC, MC, 6.0, 6.0, 388.0, 388.0);
        if e.clic {
            if let Some((x, y)) = case_sous(e, ox, oy, c, MC, MC) {
                if self.sol[y][x] != 0 {
                    if self.curseur == (x, y) {
                        self.hor = !self.hor;
                    }
                    self.curseur = (x, y);
                }
            }
        }
        let (dx, dy) = if self.hor { (1, 0) } else { (0, 1) };
        if let Some(l) = e.lettre() {
            let (x, y) = self.curseur;
            self.jeu[y][x] = l as u8;
            let (nx, ny) = (x + dx, y + dy);
            if nx < MC && ny < MC && self.sol[ny][nx] != 0 {
                self.curseur = (nx, ny);
            }
        }
        if e.efface {
            let (x, y) = self.curseur;
            if self.jeu[y][x] == 0 && x >= dx && y >= dy && self.sol[y - dy][x - dx] != 0 {
                self.curseur = (x - dx, y - dy);
            }
            let (x, y) = self.curseur;
            self.jeu[y][x] = 0;
        }
        if self.jeu == self.sol {
            self.gagne = true;
            self.resolus += 1;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(235, 238, 245));
        let (ox, oy, c) = cadre(MC, MC, 6.0, 6.0, 388.0, 388.0);
        for y in 0..MC {
            for x in 0..MC {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                if self.sol[y][x] == 0 {
                    t.rect(px, py, c, c, rgb(40, 44, 60));
                    continue;
                }
                let ici = self.curseur == (x, y);
                t.rect(px, py, c, c, if ici { rgb(255, 225, 120) } else { Color32::WHITE });
                t.cadre(px, py, c, c, 1.0, gris(120));
                if self.jeu[y][x] != 0 {
                    let juste = self.jeu[y][x] == self.sol[y][x];
                    t.texte(px + c / 2.0, py + c / 2.0 + 2.0, &(self.jeu[y][x] as char).to_string(), c * 0.6, if juste { gris(20) } else { rgb(200, 60, 60) });
                }
            }
        }
        for p in &self.poses {
            t.texte_g(ox + p.x as f32 * c + 1.0, oy + p.y as f32 * c + 5.0, &p.num.to_string(), 8.0, rgb(40, 80, 200));
        }
        let mut y = 10.0;
        for (titre, hor) in [("Horizontal →", true), ("Vertical ↓", false)] {
            t.texte_g(405.0, y, titre, 14.0, rgb(40, 60, 120));
            y += 20.0;
            for p in self.poses.iter().filter(|p| p.hor == hor) {
                t.texte_g(410.0, y, &format!("{}. {} ({} lettres)", p.num, p.indice, p.mot.len()), 12.0, gris(30));
                y += 17.0;
            }
            y += 8.0;
        }
        if self.gagne {
            bravo(t, "Grille terminée ! Clique pour une autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Solitaire ----------------

pub struct Solitaire {
    g: [[u8; 7]; 7],
    choisi: Option<(usize, usize)>,
    victoires: i64,
    fin: bool,
}

impl Solitaire {
    pub fn new() -> Self {
        let mut g = [[0u8; 7]; 7];
        for (y, l) in g.iter_mut().enumerate() {
            for (x, c) in l.iter_mut().enumerate() {
                if (2..5).contains(&x) || (2..5).contains(&y) {
                    *c = 2;
                }
            }
        }
        g[3][3] = 1;
        Solitaire { g, choisi: None, victoires: 0, fin: false }
    }
    fn billes(&self) -> usize {
        self.g.iter().flatten().filter(|c| **c == 2).count()
    }
    fn coups(&self) -> bool {
        for y in 0..7i32 {
            for x in 0..7i32 {
                if self.g[y as usize][x as usize] != 2 {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (mx, my, bx, by) = (x + dx, y + dy, x + 2 * dx, y + 2 * dy);
                    if (0..7).contains(&bx) && (0..7).contains(&by) && self.g[my as usize][mx as usize] == 2 && self.g[by as usize][bx as usize] == 1 {
                        return true;
                    }
                }
            }
        }
        false
    }
}

impl Jeu for Solitaire {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if self.fin || dans(s.x, s.y, 500.0, 340.0, 130.0, 34.0) {
            let v = self.victoires;
            *self = Solitaire { victoires: v, ..Solitaire::new() };
            return;
        }
        let (ox, oy, c) = cadre(7, 7, 120.0, 20.0, 360.0, 360.0);
        let Some((x, y)) = case_sous(e, ox, oy, c, 7, 7) else { return };
        match (self.g[y][x], self.choisi) {
            (2, _) => self.choisi = Some((x, y)),
            (1, Some((cx, cy))) => {
                let (dx, dy) = (x as i32 - cx as i32, y as i32 - cy as i32);
                if (dx.abs() == 2 && dy == 0) || (dy.abs() == 2 && dx == 0) {
                    let (mx, my) = ((cx as i32 + dx / 2) as usize, (cy as i32 + dy / 2) as usize);
                    if self.g[my][mx] == 2 {
                        self.g[my][mx] = 1;
                        self.g[cy][cx] = 1;
                        self.g[y][x] = 2;
                        self.choisi = None;
                        if !self.coups() {
                            self.fin = true;
                            if self.billes() == 1 {
                                self.victoires += 1;
                            }
                        }
                    }
                }
            }
            _ => self.choisi = None,
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 40, 30));
        t.rond(300.0, 200.0, 190.0, rgb(150, 100, 60));
        let (ox, oy, c) = cadre(7, 7, 120.0, 20.0, 360.0, 360.0);
        for y in 0..7 {
            for x in 0..7 {
                let (px, py) = (ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c);
                match self.g[y][x] {
                    1 => t.rond(px, py, c * 0.18, rgb(90, 60, 35)),
                    2 => {
                        t.rond(px, py, c * 0.18, rgb(90, 60, 35));
                        t.rond(px, py, c * 0.36, if self.choisi == Some((x, y)) { rgb(255, 210, 90) } else { rgb(80, 140, 230) });
                        t.rond(px - c * 0.1, py - c * 0.1, c * 0.1, Color32::from_white_alpha(120));
                    }
                    _ => {}
                }
            }
        }
        t.texte(560.0, 40.0, &format!("{} billes", self.billes()), 18.0, Color32::WHITE);
        t.rect_rond(500.0, 340.0, 130.0, 34.0, 6.0, rgb(200, 120, 60));
        t.texte(565.0, 357.0, "↺ Recommencer", 14.0, Color32::WHITE);
        if self.fin {
            bravo(t, &if self.billes() == 1 { "Une seule bille ! Bravo. Clique pour rejouer".to_string() } else { format!("Plus de saut possible, il reste {} billes. Clique pour rejouer", self.billes()) });
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Embouteillage ----------------

#[derive(Clone, Copy)]
struct Auto {
    x: i8,
    y: i8,
    long: i8,
    hor: bool,
}

pub struct Embouteillage {
    autos: Vec<Auto>,
    couleurs: Vec<Color32>,
    tenu: Option<(usize, f32)>,
    coups: u32,
    mini: usize,
    niveau: usize,
    gagne: bool,
}

fn occupe(autos: &[Auto], sauf: usize) -> [[bool; 6]; 6] {
    let mut g = [[false; 6]; 6];
    for (i, a) in autos.iter().enumerate() {
        if i == sauf {
            continue;
        }
        for k in 0..a.long {
            let (x, y) = if a.hor { (a.x + k, a.y) } else { (a.x, a.y + k) };
            g[y as usize][x as usize] = true;
        }
    }
    g
}

/// Positions possibles de l'auto `i` (le long de son axe).
fn positions(autos: &[Auto], i: usize) -> Vec<i8> {
    let g = occupe(autos, i);
    let a = autos[i];
    let libre = |p: i8| if a.hor { !g[a.y as usize][p as usize] } else { !g[p as usize][a.x as usize] };
    let depart = if a.hor { a.x } else { a.y };
    let mut v = vec![depart];
    let mut p = depart - 1;
    while p >= 0 && libre(p) {
        v.push(p);
        p -= 1;
    }
    let mut p = depart + a.long;
    while p < 6 && libre(p) {
        v.push(p - a.long + 1);
        p += 1;
    }
    v
}

fn resoudre_bouchon(autos: &[Auto]) -> Option<usize> {
    let cle = |a: &[Auto]| -> Vec<i8> { a.iter().map(|x| if x.hor { x.x } else { x.y }).collect() };
    let mut vu: HashSet<Vec<i8>> = HashSet::new();
    let mut file = VecDeque::new();
    vu.insert(cle(autos));
    file.push_back((autos.to_vec(), 0));
    while let Some((a, d)) = file.pop_front() {
        if a[0].x == 4 {
            return Some(d);
        }
        if vu.len() > 40000 {
            return None;
        }
        for i in 0..a.len() {
            for p in positions(&a, i) {
                let mut b = a.clone();
                if b[i].hor { b[i].x = p } else { b[i].y = p }
                if vu.insert(cle(&b)) {
                    file.push_back((b, d + 1));
                }
            }
        }
    }
    None
}

impl Embouteillage {
    pub fn new() -> Self {
        let mut e = Embouteillage { autos: vec![], couleurs: vec![], tenu: None, coups: 0, mini: 0, niveau: 1, gagne: false };
        e.generer();
        e
    }
    fn generer(&mut self) {
        let voulu = (3 + self.niveau * 2).min(16);
        let mut meilleur: (usize, Vec<Auto>) = (0, vec![]);
        for _ in 0..300 {
            let mut autos = vec![Auto { x: de(3) as i8, y: 2, long: 2, hor: true }];
            for _ in 0..(9 + de(4)) {
                let long = if rnd() < 0.3 { 3 } else { 2 };
                let hor = rnd() < 0.45;
                let (x, y) = if hor { (de(7 - long) as i8, de(6) as i8) } else { (de(6) as i8, de(7 - long) as i8) };
                if hor && y == 2 {
                    continue;
                }
                let a = Auto { x, y, long: long as i8, hor };
                let g = occupe(&autos, usize::MAX);
                if (0..a.long).all(|k| if hor { !g[y as usize][(x + k) as usize] } else { !g[(y + k) as usize][x as usize] }) {
                    autos.push(a);
                }
            }
            if let Some(d) = resoudre_bouchon(&autos) {
                if d > meilleur.0 {
                    meilleur = (d, autos);
                    if meilleur.0 >= voulu {
                        break;
                    }
                }
            }
        }
        self.mini = meilleur.0;
        self.autos = meilleur.1;
        self.couleurs = (0..self.autos.len()).map(|i| if i == 0 { rgb(230, 40, 40) } else { Color32::from_rgb(60 + de(160) as u8, 80 + de(150) as u8, 100 + de(150) as u8) }).collect();
        self.coups = 0;
        self.gagne = false;
    }
}

impl Jeu for Embouteillage {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.niveau += 1;
                self.generer();
            }
            return;
        }
        let (ox, oy, c) = cadre(6, 6, 150.0, 30.0, 340.0, 340.0);
        let Some(s) = e.souris else { return };
        if e.clic {
            if let Some((x, y)) = case_sous(e, ox, oy, c, 6, 6) {
                if let Some(i) = self.autos.iter().position(|a| (0..a.long).any(|k| if a.hor { (a.x + k, a.y) == (x as i8, y as i8) } else { (a.x, a.y + k) == (x as i8, y as i8) })) {
                    let a = self.autos[i];
                    let depart = if a.hor { s.x - ox - a.x as f32 * c } else { s.y - oy - a.y as f32 * c };
                    self.tenu = Some((i, depart));
                }
            }
        }
        if let Some((i, prise)) = self.tenu {
            let a = self.autos[i];
            let voulu = ((if a.hor { s.x - ox } else { s.y - oy } - prise) / c).round() as i8;
            let pos = positions(&self.autos, i);
            let actuel = if a.hor { a.x } else { a.y };
            // on va vers la position voulue tant que c'est libre
            let mut p = actuel;
            while p != voulu && pos.contains(&(p + (voulu - p).signum())) {
                p += (voulu - p).signum();
            }
            if p != actuel {
                if a.hor { self.autos[i].x = p } else { self.autos[i].y = p }
            }
            if e.lache {
                self.tenu = None;
                self.coups += 1;
                if self.autos[0].x == 4 {
                    self.gagne = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(50, 55, 60));
        let (ox, oy, c) = cadre(6, 6, 150.0, 30.0, 340.0, 340.0);
        t.rect(ox - 8.0, oy - 8.0, c * 6.0 + 16.0, c * 6.0 + 16.0, rgb(120, 120, 130));
        t.rect(ox, oy, c * 6.0, c * 6.0, rgb(80, 80, 90));
        t.rect(ox + c * 6.0, oy + c * 2.0, 20.0, c, rgb(80, 80, 90));
        t.texte(ox + c * 6.0 + 40.0, oy + c * 2.5, "SORTIE", 13.0, rgb(255, 220, 120));
        for (i, a) in self.autos.iter().enumerate() {
            let (w, h) = if a.hor { (a.long as f32 * c, c) } else { (c, a.long as f32 * c) };
            let (x, y) = (ox + a.x as f32 * c + 4.0, oy + a.y as f32 * c + 4.0);
            t.rect_rond(x, y, w - 8.0, h - 8.0, 8.0, self.couleurs[i]);
            t.rect_rond(x + 6.0, y + 6.0, w - 20.0, h - 20.0, 5.0, Color32::from_white_alpha(40));
        }
        t.texte(320.0, 14.0, &format!("Niveau {} · {} déplacements (le minimum est {})", self.niveau, self.coups, self.mini), 14.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "La voiture rouge est sortie ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Compte 24 ----------------

fn faisable(v: &[f64], cible: f64) -> bool {
    if v.len() == 1 {
        return (v[0] - cible).abs() < 1e-6;
    }
    for i in 0..v.len() {
        for j in 0..v.len() {
            if i == j {
                continue;
            }
            let reste: Vec<f64> = (0..v.len()).filter(|&k| k != i && k != j).map(|k| v[k]).collect();
            let (a, b) = (v[i], v[j]);
            let mut essais = vec![a + b, a - b, a * b];
            if b.abs() > 1e-9 {
                essais.push(a / b);
            }
            for r in essais {
                let mut w = reste.clone();
                w.push(r);
                if faisable(&w, cible) {
                    return true;
                }
            }
        }
    }
    false
}

fn joli(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        // fraction simple
        for d in 2..=24 {
            let n = x * d as f64;
            if (n - n.round()).abs() < 1e-6 {
                return format!("{}/{}", n.round() as i64, d);
            }
        }
        format!("{x:.2}")
    }
}

pub struct Compte24 {
    depart: Vec<f64>,
    v: Vec<Option<f64>>,
    choisi: Option<usize>,
    op: Option<u8>,
    resolus: i64,
    temps: f32,
    gagne: bool,
    passes: u32,
}

impl Compte24 {
    pub fn new() -> Self {
        let mut c = Compte24 { depart: vec![], v: vec![], choisi: None, op: None, resolus: 0, temps: 0.0, gagne: false, passes: 0 };
        c.generer();
        c
    }
    fn generer(&mut self) {
        loop {
            let d: Vec<f64> = (0..4).map(|_| (1 + de(13)) as f64).collect();
            if faisable(&d, 24.0) {
                self.depart = d;
                break;
            }
        }
        self.v = self.depart.iter().map(|x| Some(*x)).collect();
        self.choisi = None;
        self.op = None;
        self.temps = 0.0;
        self.gagne = false;
    }
    fn carte(i: usize) -> (f32, f32) {
        (95.0 + i as f32 * 120.0, 120.0)
    }
}

impl Jeu for Compte24 {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.gagne {
            self.temps += dt;
        }
        if !e.clic {
            return;
        }
        if self.gagne {
            self.generer();
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 150.0, 340.0, 150.0, 36.0) {
            self.v = self.depart.iter().map(|x| Some(*x)).collect();
            self.choisi = None;
            self.op = None;
            return;
        }
        if dans(s.x, s.y, 340.0, 340.0, 150.0, 36.0) {
            self.passes += 1;
            self.generer();
            return;
        }
        for (k, _) in ["+", "−", "×", "÷"].iter().enumerate() {
            if dans(s.x, s.y, 150.0 + k as f32 * 90.0, 240.0, 70.0, 56.0) && self.choisi.is_some() {
                self.op = Some(k as u8);
                return;
            }
        }
        for i in 0..4 {
            let (x, y) = Self::carte(i);
            if dans(s.x, s.y, x, y, 90.0, 90.0) {
                let Some(b) = self.v[i] else { return };
                match (self.choisi, self.op) {
                    (Some(j), Some(op)) if j != i => {
                        let a = self.v[j].unwrap();
                        let r = match op {
                            0 => a + b,
                            1 => a - b,
                            2 => a * b,
                            _ => {
                                if b == 0.0 {
                                    return;
                                }
                                a / b
                            }
                        };
                        self.v[j] = None;
                        self.v[i] = Some(r);
                        self.choisi = Some(i);
                        self.op = None;
                        let restants: Vec<f64> = self.v.iter().flatten().copied().collect();
                        if restants.len() == 1 && (restants[0] - 24.0).abs() < 1e-6 {
                            self.gagne = true;
                            self.resolus += 1;
                        }
                    }
                    _ => {
                        self.choisi = if self.choisi == Some(i) { None } else { Some(i) };
                        self.op = None;
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 60, 50));
        t.texte(320.0, 50.0, "Fais 24 !", 30.0, rgb(255, 220, 120));
        for i in 0..4 {
            let (x, y) = Self::carte(i);
            if let Some(v) = self.v[i] {
                let choisi = self.choisi == Some(i);
                t.rect_rond(x, y, 90.0, 90.0, 12.0, if choisi { rgb(255, 220, 120) } else { Color32::WHITE });
                t.texte(x + 45.0, y + 45.0, &joli(v), if joli(v).len() > 3 { 22.0 } else { 34.0 }, gris(30));
            } else {
                t.rect_rond(x, y, 90.0, 90.0, 12.0, Color32::from_white_alpha(20));
            }
        }
        for (k, o) in ["+", "−", "×", "÷"].iter().enumerate() {
            let x = 150.0 + k as f32 * 90.0;
            t.rect_rond(x, 240.0, 70.0, 56.0, 10.0, if self.op == Some(k as u8) { rgb(255, 160, 60) } else { rgb(70, 120, 100) });
            t.texte(x + 35.0, 268.0, o, 30.0, Color32::WHITE);
        }
        t.rect_rond(150.0, 340.0, 150.0, 36.0, 8.0, rgb(90, 100, 110));
        t.texte(225.0, 358.0, "↺ Recommencer", 14.0, Color32::WHITE);
        t.rect_rond(340.0, 340.0, 150.0, 36.0, 8.0, rgb(90, 100, 110));
        t.texte(415.0, 358.0, "⏭ Autres nombres", 14.0, Color32::WHITE);
        t.texte_g(10.0, 14.0, &format!("{:.0} s", self.temps), 14.0, gris(200));
        if self.gagne {
            bravo(t, &format!("24 en {:.0} secondes ! Clique pour d'autres nombres", self.temps));
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- D'une seule traite ----------------

pub struct Traite {
    pts: Vec<(f32, f32)>,
    aretes: Vec<(usize, usize, bool)>,
    chemin: Vec<usize>,
    niveau: usize,
    gagne: bool,
}

impl Traite {
    pub fn new() -> Self {
        let mut t = Traite { pts: vec![], aretes: vec![], chemin: vec![], niveau: 1, gagne: false };
        t.generer();
        t
    }
    fn generer(&mut self) {
        // une promenade au hasard sur un réseau de points : elle-même est la solution
        let (w, h) = (5usize, 4usize);
        let pos = |k: usize| (140.0 + (k % w) as f32 * 90.0 + entre(-12.0, 12.0), 60.0 + (k / w) as f32 * 90.0 + entre(-12.0, 12.0));
        let voisins = |k: usize| -> Vec<usize> {
            let (x, y) = ((k % w) as i32, (k / w) as i32);
            let mut v = vec![];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                    v.push(ny as usize * w + nx as usize);
                }
            }
            v
        };
        let longueur = (7 + self.niveau * 2).min(26);
        let mut aretes: Vec<(usize, usize)> = vec![];
        let mut k = de(w * h);
        let mut croix: Vec<((f32, f32), (f32, f32))> = vec![];
        let pts: Vec<(f32, f32)> = (0..w * h).map(pos).collect();
        for _ in 0..longueur {
            let choix: Vec<usize> = voisins(k).into_iter().filter(|&n| {
                let a = (k.min(n), k.max(n));
                !aretes.contains(&a) && !croix.iter().any(|&(p, q)| se_croisent(p, q, pts[k], pts[n]))
            }).collect();
            if choix.is_empty() {
                break;
            }
            let n = choix[de(choix.len())];
            aretes.push((k.min(n), k.max(n)));
            croix.push((pts[k], pts[n]));
            k = n;
        }
        if aretes.len() < 6 {
            return self.generer();
        }
        self.pts = pts;
        self.aretes = aretes.into_iter().map(|(a, b)| (a, b, false)).collect();
        self.chemin.clear();
        self.gagne = false;
    }
    fn utilise(&self) -> bool {
        self.aretes.iter().any(|a| a.2)
    }
}

impl Jeu for Traite {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.niveau += 1;
            self.generer();
            return;
        }
        let Some(s) = e.souris else { return };
        if dans(s.x, s.y, 10.0, 360.0, 140.0, 32.0) {
            for a in &mut self.aretes {
                a.2 = false;
            }
            self.chemin.clear();
            return;
        }
        let Some(p) = (0..self.pts.len()).find(|&i| dist((s.x, s.y), self.pts[i]) < 18.0) else { return };
        if !self.aretes.iter().any(|a| a.0 == p || a.1 == p) {
            return;
        }
        match self.chemin.last() {
            None => self.chemin.push(p),
            Some(&d) => {
                if let Some(a) = self.aretes.iter_mut().find(|a| !a.2 && ((a.0 == d && a.1 == p) || (a.1 == d && a.0 == p))) {
                    a.2 = true;
                    self.chemin.push(p);
                    if self.aretes.iter().all(|a| a.2) {
                        self.gagne = true;
                    }
                } else if !self.utilise() {
                    self.chemin = vec![p];
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 248, 240));
        for &(a, b, fait) in &self.aretes {
            let (p, q) = (self.pts[a], self.pts[b]);
            t.trait_(p.0, p.1, q.0, q.1, if fait { 6.0 } else { 3.0 }, if fait { rgb(40, 120, 230) } else { gris(170) });
        }
        for (i, &(x, y)) in self.pts.iter().enumerate() {
            if !self.aretes.iter().any(|a| a.0 == i || a.1 == i) {
                continue;
            }
            let ici = self.chemin.last() == Some(&i);
            t.rond(x, y, if ici { 11.0 } else { 8.0 }, if ici { rgb(240, 90, 60) } else { gris(70) });
        }
        let restent = self.aretes.iter().filter(|a| !a.2).count();
        t.texte(320.0, 14.0, &format!("Niveau {} · {} trait(s) restant(s)", self.niveau, restent), 15.0, gris(40));
        t.rect_rond(10.0, 360.0, 140.0, 32.0, 6.0, rgb(200, 120, 60));
        t.texte(80.0, 376.0, "↺ Recommencer", 14.0, Color32::WHITE);
        if !self.gagne && self.chemin.last().is_some_and(|&d| !self.aretes.iter().any(|a| !a.2 && (a.0 == d || a.1 == d))) && restent > 0 {
            t.texte(400.0, 376.0, "Coincé ! Recommence (indice : pars d'un point impair)", 13.0, rgb(200, 60, 60));
        }
        if self.gagne {
            bravo(t, "Dessiné d'une seule traite ! Clique pour le suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Sudoku samouraï ----------------

/// Coin haut-gauche des 5 grilles dans le grand carré 21 × 21.
const COINS: [(usize, usize); 5] = [(0, 0), (12, 0), (6, 6), (0, 12), (12, 12)];
const SA: usize = 21;

fn remplir(g: &mut [u8; 81], fixe: &[bool; 81], k: usize) -> bool {
    if k == 81 {
        return true;
    }
    if fixe[k] {
        return remplir(g, fixe, k + 1);
    }
    let mut ch: Vec<u8> = (1..=9).collect();
    melanger(&mut ch);
    for v in ch {
        let (x, y) = (k % 9, k / 9);
        let ok = (0..9).all(|i| g[y * 9 + i] != v && g[i * 9 + x] != v) && {
            let (bx, by) = (x / 3 * 3, y / 3 * 3);
            (0..9).all(|i| g[(by + i / 3) * 9 + bx + i % 3] != v)
        };
        if ok {
            g[k] = v;
            if remplir(g, fixe, k + 1) {
                return true;
            }
            g[k] = 0;
        }
    }
    false
}

pub struct Samourai {
    sol: [[u8; SA]; SA],
    jeu: [[u8; SA]; SA],
    donne: [[bool; SA]; SA],
    curseur: Option<(usize, usize)>,
    gagne: bool,
    resolus: i64,
}

fn dans_grille(x: usize, y: usize) -> bool {
    COINS.iter().any(|&(cx, cy)| x >= cx && x < cx + 9 && y >= cy && y < cy + 9)
}

impl Samourai {
    pub fn new() -> Self {
        let mut s = Samourai { sol: [[0; SA]; SA], jeu: [[0; SA]; SA], donne: [[false; SA]; SA], curseur: None, gagne: false, resolus: 0 };
        s.generer();
        s
    }
    fn generer(&mut self) {
        let mut sol = [[0u8; SA]; SA];
        // d'abord la grille du milieu, puis les coins qui partagent un carré avec elle
        for &i in &[2usize, 0, 1, 3, 4] {
            let (cx, cy) = COINS[i];
            let mut g = [0u8; 81];
            let mut fixe = [false; 81];
            for k in 0..81 {
                let v = sol[cy + k / 9][cx + k % 9];
                if v != 0 {
                    g[k] = v;
                    fixe[k] = true;
                }
            }
            if !remplir(&mut g, &fixe, 0) {
                return self.generer();
            }
            for k in 0..81 {
                sol[cy + k / 9][cx + k % 9] = g[k];
            }
        }
        self.sol = sol;
        self.donne = [[false; SA]; SA];
        self.jeu = [[0; SA]; SA];
        for y in 0..SA {
            for x in 0..SA {
                if dans_grille(x, y) && rnd() < 0.45 {
                    self.donne[y][x] = true;
                    self.jeu[y][x] = sol[y][x];
                }
            }
        }
        self.curseur = None;
        self.gagne = false;
    }
    /// Vrai si la valeur en (x, y) n'entre en conflit avec rien.
    fn sans_conflit(&self, x: usize, y: usize) -> bool {
        let v = self.jeu[y][x];
        for &(cx, cy) in &COINS {
            if !(x >= cx && x < cx + 9 && y >= cy && y < cy + 9) {
                continue;
            }
            for i in 0..9 {
                if (cx + i != x && self.jeu[y][cx + i] == v) || (cy + i != y && self.jeu[cy + i][x] == v) {
                    return false;
                }
            }
            let (bx, by) = (cx + (x - cx) / 3 * 3, cy + (y - cy) / 3 * 3);
            for i in 0..9 {
                let (px, py) = (bx + i % 3, by + i / 3);
                if (px, py) != (x, y) && self.jeu[py][px] == v {
                    return false;
                }
            }
        }
        true
    }
}

impl Jeu for Samourai {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        let (ox, oy, c) = cadre(SA, SA, 6.0, 6.0, 388.0, 388.0);
        let mut chiffre = e.chiffre();
        if e.clic {
            if let Some((x, y)) = case_sous(e, ox, oy, c, SA, SA) {
                if dans_grille(x, y) && !self.donne[y][x] {
                    self.curseur = Some((x, y));
                }
            }
            if let Some(s) = e.souris {
                for k in 0..10u8 {
                    let (px, py) = (440.0 + (k % 3) as f32 * 60.0, 60.0 + (k / 3) as f32 * 60.0);
                    if dans(s.x, s.y, px, py, 52.0, 52.0) {
                        chiffre = Some(if k == 9 { 0 } else { k + 1 });
                    }
                }
            }
        }
        if let Some((x, y)) = self.curseur {
            if let Some(d) = chiffre {
                self.jeu[y][x] = d;
            }
            if e.efface {
                self.jeu[y][x] = 0;
            }
        }
        if chiffre.is_some() {
            let plein = (0..SA).all(|y| (0..SA).all(|x| !dans_grille(x, y) || self.jeu[y][x] != 0));
            if plein && (0..SA).all(|y| (0..SA).all(|x| !dans_grille(x, y) || self.sans_conflit(x, y))) {
                self.gagne = true;
                self.resolus += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 240, 230));
        let (ox, oy, c) = cadre(SA, SA, 6.0, 6.0, 388.0, 388.0);
        for y in 0..SA {
            for x in 0..SA {
                if !dans_grille(x, y) {
                    continue;
                }
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                let ici = self.curseur == Some((x, y));
                t.rect(px, py, c, c, if ici { rgb(255, 225, 120) } else if self.donne[y][x] { rgb(230, 230, 236) } else { Color32::WHITE });
                t.cadre(px, py, c, c, 0.5, gris(170));
                let v = self.jeu[y][x];
                if v != 0 {
                    let couleur = if self.donne[y][x] { gris(20) } else if self.sans_conflit(x, y) { rgb(30, 80, 200) } else { rgb(220, 50, 50) };
                    t.texte(px + c / 2.0, py + c / 2.0 + 1.0, &v.to_string(), c * 0.7, couleur);
                }
            }
        }
        for &(cx, cy) in &COINS {
            for b in 0..9 {
                let (bx, by) = (cx + b % 3 * 3, cy + b / 3 * 3);
                t.cadre(ox + bx as f32 * c, oy + by as f32 * c, c * 3.0, c * 3.0, 1.5, gris(40));
            }
        }
        for k in 0..10u8 {
            let (px, py) = (440.0 + (k % 3) as f32 * 60.0, 60.0 + (k / 3) as f32 * 60.0);
            t.rect_rond(px, py, 52.0, 52.0, 8.0, rgb(210, 200, 185));
            t.texte(px + 26.0, py + 26.0, &if k == 9 { "⌫".to_string() } else { (k + 1).to_string() }, 22.0, gris(30));
        }
        t.texte(530.0, 330.0, "Rouge = conflit", 13.0, rgb(220, 50, 50));
        if self.gagne {
            bravo(t, "Les 5 grilles sont remplies ! Clique pour une autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Trios ----------------

pub struct Trios {
    pioche: Vec<u8>,
    table: Vec<u8>,
    choix: Vec<usize>,
    trouves: i64,
    message: String,
    temps: f32,
    erreur: f32,
}

fn attr(c: u8, k: u32) -> u8 {
    c / 3u8.pow(k) % 3
}

fn est_trio(a: u8, b: u8, c: u8) -> bool {
    (0..4).all(|k| (attr(a, k) + attr(b, k) + attr(c, k)) % 3 == 0)
}

impl Trios {
    pub fn new() -> Self {
        let mut pioche: Vec<u8> = (0..81).collect();
        melanger(&mut pioche);
        let mut t = Trios { pioche, table: vec![], choix: vec![], trouves: 0, message: "Trouve un trio !".into(), temps: 180.0, erreur: 0.0 };
        t.completer();
        t
    }
    fn existe(&self) -> bool {
        let n = self.table.len();
        (0..n).any(|i| (i + 1..n).any(|j| (j + 1..n).any(|k| est_trio(self.table[i], self.table[j], self.table[k]))))
    }
    fn completer(&mut self) {
        while self.table.len() < 12 || !self.existe() {
            if self.pioche.is_empty() {
                let mut p: Vec<u8> = (0..81).filter(|c| !self.table.contains(c)).collect();
                melanger(&mut p);
                self.pioche = p;
            }
            if self.table.len() >= 18 {
                // trop de cartes sans trio : on rebat
                self.pioche.extend(self.table.drain(..));
                melanger(&mut self.pioche);
                continue;
            }
            for _ in 0..3 {
                if let Some(c) = self.pioche.pop() {
                    self.table.push(c);
                }
            }
        }
    }
    fn place(&self, i: usize) -> (f32, f32, f32, f32) {
        let colonnes = self.table.len().div_ceil(3);
        let w = (560.0 / colonnes as f32).min(100.0);
        (20.0 + (i / 3) as f32 * (w + 6.0), 40.0 + (i % 3) as f32 * 112.0, w, 104.0)
    }
}

fn dessine_carte(t: &Toile, x: f32, y: f32, w: f32, h: f32, c: u8, choisie: bool) {
    t.rect_rond(x, y, w, h, 8.0, if choisie { rgb(255, 240, 180) } else { Color32::WHITE });
    t.cadre(x, y, w, h, if choisie { 3.0 } else { 1.0 }, if choisie { rgb(240, 150, 30) } else { gris(170) });
    let n = attr(c, 0) + 1;
    let forme = attr(c, 1);
    let couleur = [rgb(220, 40, 60), rgb(40, 160, 70), rgb(110, 50, 200)][attr(c, 2) as usize];
    let remplissage = attr(c, 3);
    for i in 0..n {
        let cy = y + h / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * 28.0;
        let cx = x + w / 2.0;
        let pts: Vec<(f32, f32)> = match forme {
            0 => (0..16).map(|k| {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                (cx + a.cos() * 24.0, cy + a.sin() * 10.0)
            }).collect(),
            1 => vec![(cx - 26.0, cy), (cx, cy - 11.0), (cx + 26.0, cy), (cx, cy + 11.0)],
            _ => vec![(cx - 24.0, cy - 10.0), (cx + 24.0, cy - 10.0), (cx + 24.0, cy + 10.0), (cx - 24.0, cy + 10.0)],
        };
        match remplissage {
            0 => t.poly(&pts, couleur),
            1 => t.poly(&pts, Color32::from_rgba_unmultiplied(couleur.r(), couleur.g(), couleur.b(), 70)),
            _ => {}
        }
        t.boucle(&pts, 2.0, couleur);
    }
}

impl Jeu for Trios {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        self.erreur -= dt;
        if !e.clic || self.temps <= 0.0 {
            return;
        }
        let Some(s) = e.souris else { return };
        for i in 0..self.table.len() {
            let (x, y, w, h) = self.place(i);
            if dans(s.x, s.y, x, y, w, h) {
                if let Some(p) = self.choix.iter().position(|&c| c == i) {
                    self.choix.remove(p);
                } else {
                    self.choix.push(i);
                }
            }
        }
        if self.choix.len() == 3 {
            let (a, b, c) = (self.table[self.choix[0]], self.table[self.choix[1]], self.table[self.choix[2]]);
            if est_trio(a, b, c) {
                self.trouves += 1;
                self.temps += 10.0;
                let mut ch = self.choix.clone();
                ch.sort_unstable_by(|a, b| b.cmp(a));
                for i in ch {
                    self.table.remove(i);
                }
                self.message = "Trio ! +10 secondes".into();
                self.completer();
            } else {
                self.message = "Ce n'est pas un trio".into();
                self.erreur = 0.6;
                self.temps -= 5.0;
            }
            self.choix.clear();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(if self.erreur > 0.0 { rgb(90, 40, 40) } else { rgb(40, 70, 90) });
        for (i, &c) in self.table.iter().enumerate() {
            let (x, y, w, h) = self.place(i);
            dessine_carte(t, x, y, w, h, c, self.choix.contains(&i));
        }
        t.texte_g(20.0, 18.0, &format!("{} trio(s) · {}", self.trouves, self.message), 15.0, Color32::WHITE);
        t.jauge(440.0, 12.0, 190.0, 12.0, self.temps / 180.0, rgb(120, 220, 140));
    }
    fn score(&self) -> i64 {
        self.trouves
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Les différences ----------------

#[derive(Clone, Copy)]
struct Forme {
    x: f32,
    y: f32,
    r: f32,
    sorte: u8,
    c: Color32,
}

pub struct Differences {
    gauche: Vec<Forme>,
    droite: Vec<Forme>,
    diffs: Vec<((f32, f32), bool)>,
    erreurs: u32,
    total: i64,
    rate: Option<((f32, f32), f32)>,
}

fn palette() -> Color32 {
    [rgb(230, 70, 70), rgb(250, 190, 40), rgb(70, 180, 90), rgb(60, 120, 230), rgb(170, 90, 210), rgb(250, 140, 60), rgb(240, 120, 180)][de(7)]
}

fn dessine_forme(t: &Toile, f: &Forme, dx: f32) {
    let (x, y, r) = (f.x + dx, f.y, f.r);
    match f.sorte {
        0 => t.rond(x, y, r, f.c),
        1 => t.rect_rond(x - r, y - r, r * 2.0, r * 2.0, 3.0, f.c),
        2 => t.poly(&[(x, y - r), (x + r, y + r * 0.8), (x - r, y + r * 0.8)], f.c),
        3 => {
            // arbre
            t.rect(x - r * 0.15, y, r * 0.3, r, rgb(120, 80, 40));
            t.rond(x, y - r * 0.2, r * 0.8, f.c);
        }
        _ => {
            // étoile
            let pts: Vec<(f32, f32)> = (0..10).map(|k| {
                let a = k as f32 / 10.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let rr = if k % 2 == 0 { r } else { r * 0.45 };
                (x + a.cos() * rr, y + a.sin() * rr)
            }).collect();
            for k in 0..5 {
                t.poly(&[(x, y), pts[k * 2], pts[(k * 2 + 1) % 10]], f.c);
                t.poly(&[(x, y), pts[(k * 2 + 1) % 10], pts[(k * 2 + 2) % 10]], f.c);
            }
        }
    }
}

impl Differences {
    pub fn new() -> Self {
        let mut d = Differences { gauche: vec![], droite: vec![], diffs: vec![], erreurs: 0, total: 0, rate: None };
        d.generer();
        d
    }
    fn generer(&mut self) {
        let mut formes: Vec<Forme> = vec![];
        while formes.len() < 22 {
            let f = Forme { x: entre(25.0, 285.0), y: entre(55.0, 375.0), r: entre(10.0, 24.0), sorte: de(5) as u8, c: palette() };
            if formes.iter().all(|g| dist((f.x, f.y), (g.x, g.y)) > f.r + g.r + 6.0) {
                formes.push(f);
            }
        }
        let mut droite = formes.clone();
        let mut ids: Vec<usize> = (0..formes.len()).collect();
        melanger(&mut ids);
        let mut diffs = vec![];
        for &i in &ids[..5] {
            let f = &mut droite[i];
            match de(4) {
                0 => {
                    let mut c = palette();
                    while c == f.c {
                        c = palette();
                    }
                    f.c = c;
                }
                1 => f.r *= if f.r > 16.0 { 0.55 } else { 1.6 },
                2 => f.sorte = (f.sorte + 1 + de(4) as u8) % 5,
                _ => f.r = 0.0, // disparue
            }
            diffs.push(((formes[i].x, formes[i].y), false));
        }
        self.gauche = formes;
        self.droite = droite;
        self.diffs = diffs;
        self.erreurs = 0;
    }
}

impl Jeu for Differences {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some((_, ref mut t)) = self.rate {
            *t -= dt;
            if *t <= 0.0 {
                self.rate = None;
            }
        }
        if !e.clic {
            return;
        }
        if self.diffs.iter().all(|d| d.1) {
            self.generer();
            return;
        }
        let Some(s) = e.souris else { return };
        let x = if s.x > 320.0 { s.x - 320.0 } else { s.x };
        if let Some(d) = self.diffs.iter_mut().find(|d| !d.1 && dist((x, s.y), d.0) < 30.0) {
            d.1 = true;
            self.total += 1;
        } else {
            self.erreurs += 1;
            self.rate = Some(((s.x, s.y), 0.5));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(gris(40));
        for (dx, formes) in [(10.0, &self.gauche), (330.0, &self.droite)] {
            t.rect_rond(dx, 40.0, 300.0, 350.0, 8.0, rgb(200, 235, 255));
            t.rect(dx, 290.0, 300.0, 100.0, rgb(150, 210, 120));
            for f in formes.iter() {
                if f.r > 0.0 {
                    dessine_forme(t, f, dx - 10.0);
                }
            }
            for d in self.diffs.iter().filter(|d| d.1) {
                t.cercle(d.0 .0 + dx - 10.0, d.0 .1, 28.0, 3.0, rgb(240, 40, 40));
            }
        }
        let trouvees = self.diffs.iter().filter(|d| d.1).count();
        t.texte(320.0, 18.0, &format!("{trouvees} / 5 différences · {} clic(s) ratés", self.erreurs), 15.0, Color32::WHITE);
        if let Some(((x, y), _)) = self.rate {
            t.texte(x, y, "✗", 26.0, rgb(255, 80, 80));
        }
        if trouvees == 5 {
            bravo(t, "Les 5 différences trouvées ! Clique pour une autre image");
        }
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Glissades sur la glace ----------------

const GW: usize = 14;
const GH: usize = 9;

pub struct Glace {
    rochers: [[bool; GW]; GH],
    joueur: (i32, i32),
    depart: (i32, i32),
    but: (i32, i32),
    mini: usize,
    coups: u32,
    anim: Option<((f32, f32), f32)>,
    niveau: usize,
    gagne: bool,
}

fn glisser(r: &[[bool; GW]; GH], p: (i32, i32), d: (i32, i32), but: (i32, i32)) -> (i32, i32) {
    let mut q = p;
    loop {
        if q == but {
            return q;
        }
        let n = (q.0 + d.0, q.1 + d.1);
        if n.0 < 0 || n.1 < 0 || n.0 >= GW as i32 || n.1 >= GH as i32 || r[n.1 as usize][n.0 as usize] {
            return q;
        }
        q = n;
    }
}

impl Glace {
    pub fn new() -> Self {
        let mut g = Glace { rochers: [[false; GW]; GH], joueur: (0, 0), depart: (0, 0), but: (0, 0), mini: 0, coups: 0, anim: None, niveau: 1, gagne: false };
        g.generer();
        g
    }
    fn generer(&mut self) {
        let voulu = (3 + self.niveau).min(12);
        let mut meilleur = (0, [[false; GW]; GH], (0, 0), (0, 0));
        for _ in 0..400 {
            let mut r = [[false; GW]; GH];
            for _ in 0..(14 + de(10)) {
                r[de(GH)][de(GW)] = true;
            }
            let dep = (de(GW) as i32, de(GH) as i32);
            let but = (de(GW) as i32, de(GH) as i32);
            if r[dep.1 as usize][dep.0 as usize] || r[but.1 as usize][but.0 as usize] || dep == but {
                continue;
            }
            // parcours en largeur
            let mut d = [[usize::MAX; GW]; GH];
            d[dep.1 as usize][dep.0 as usize] = 0;
            let mut file = VecDeque::from([dep]);
            while let Some(p) = file.pop_front() {
                for dir in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let q = glisser(&r, p, dir, but);
                    if d[q.1 as usize][q.0 as usize] == usize::MAX {
                        d[q.1 as usize][q.0 as usize] = d[p.1 as usize][p.0 as usize] + 1;
                        file.push_back(q);
                    }
                }
            }
            let n = d[but.1 as usize][but.0 as usize];
            if n != usize::MAX && n > meilleur.0 {
                meilleur = (n, r, dep, but);
                if n >= voulu {
                    break;
                }
            }
        }
        self.mini = meilleur.0;
        self.rochers = meilleur.1;
        self.depart = meilleur.2;
        self.joueur = meilleur.2;
        self.but = meilleur.3;
        self.coups = 0;
        self.gagne = false;
        self.anim = None;
    }
}

impl Jeu for Glace {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic || e.solo.action() {
                self.niveau += 1;
                self.generer();
            }
            return;
        }
        if let Some((_, ref mut t)) = self.anim {
            *t -= dt * 4.0;
            if *t <= 0.0 {
                self.anim = None;
                if self.joueur == self.but {
                    self.gagne = true;
                }
            }
            return;
        }
        if e.clic {
            if let Some(s) = e.souris {
                if dans(s.x, s.y, 10.0, 366.0, 140.0, 30.0) {
                    self.joueur = self.depart;
                    self.coups = 0;
                    return;
                }
            }
        }
        let m = e.solo;
        let dir = if m.appui[0] { Some((-1, 0)) } else if m.appui[1] { Some((1, 0)) } else if m.appui[2] { Some((0, -1)) } else if m.appui[3] { Some((0, 1)) } else { None };
        if let Some(d) = dir {
            let q = glisser(&self.rochers, self.joueur, d, self.but);
            if q != self.joueur {
                self.anim = Some(((self.joueur.0 as f32, self.joueur.1 as f32), 1.0));
                self.joueur = q;
                self.coups += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(20, 40, 70));
        let (ox, oy, c) = cadre(GW, GH, 10.0, 30.0, 620.0, 330.0);
        for y in 0..GH {
            for x in 0..GW {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                t.rect(px, py, c, c, if (x + y) % 2 == 0 { rgb(200, 230, 250) } else { rgb(185, 220, 245) });
                if self.rochers[y][x] {
                    t.rond(px + c / 2.0, py + c / 2.0, c * 0.42, rgb(110, 105, 100));
                    t.rond(px + c * 0.4, py + c * 0.4, c * 0.15, rgb(150, 145, 140));
                }
            }
        }
        let (bx, by) = (ox + self.but.0 as f32 * c, oy + self.but.1 as f32 * c);
        t.rect(bx + c * 0.3, by + c * 0.15, 3.0, c * 0.7, gris(60));
        t.poly(&[(bx + c * 0.33, by + c * 0.15), (bx + c * 0.8, by + c * 0.3), (bx + c * 0.33, by + c * 0.45)], rgb(230, 40, 40));
        let (mut jx, mut jy) = (self.joueur.0 as f32, self.joueur.1 as f32);
        if let Some(((ax, ay), k)) = self.anim {
            jx = jx + (ax - jx) * k;
            jy = jy + (ay - jy) * k;
        }
        let (px, py) = (ox + (jx + 0.5) * c, oy + (jy + 0.5) * c);
        t.rond(px, py, c * 0.38, rgb(30, 30, 40));
        t.rond(px, py + c * 0.08, c * 0.25, Color32::WHITE);
        t.rond(px - c * 0.1, py - c * 0.15, c * 0.06, Color32::WHITE);
        t.rond(px + c * 0.1, py - c * 0.15, c * 0.06, Color32::WHITE);
        t.poly(&[(px - c * 0.08, py - c * 0.04), (px + c * 0.08, py - c * 0.04), (px, py + c * 0.06)], rgb(250, 160, 30));
        t.texte(320.0, 14.0, &format!("Niveau {} · {} glissade(s), le minimum est {}", self.niveau, self.coups, self.mini), 14.0, Color32::WHITE);
        t.rect_rond(10.0, 366.0, 140.0, 30.0, 6.0, rgb(200, 120, 60));
        t.texte(80.0, 381.0, "↺ Recommencer", 14.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Le pingouin est arrivé ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}
