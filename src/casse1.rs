//! Salle des casse-têtes, jeux 1 : tuyaux, laser et miroirs, nonogrammes en couleurs, kakuro, ponts entre îles,
//! boucle autour des chiffres, tangram, pentominos, code couleur, dominos, 4 en ligne en 3D, morpion ultime.
use crate::arcade::*;
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🚰 Tuyaux", aide: "Clique sur les tuyaux pour les tourner. Relie toute la grille au robinet.", creer: || Box::new(Tuyaux::new()) },
        Def { nom: "🔦 Laser et miroirs", aide: "Clique sur une case pour poser un miroir / ou \\ (nombre limité). Le laser doit toucher la cible.", creer: || Box::new(Miroirs::new()) },
        Def { nom: "🎨 Nonogrammes en couleurs", aide: "Choisis une couleur en bas, clique pour peindre. Les chiffres disent les longueurs de chaque couleur, dans l'ordre. Clic droit : croix.", creer: || Box::new(Nonogramme::new()) },
        Def { nom: "➕ Kakuro", aide: "Chaque groupe de cases blanches fait la somme indiquée, sans chiffre en double. Clique une case puis tape un chiffre (ou le pavé à droite).", creer: || Box::new(Kakuro::new()) },
        Def { nom: "🌉 Ponts entre îles", aide: "Clique une île puis une autre en ligne pour poser un pont (1, 2, puis aucun). Chaque île a autant de ponts que son chiffre, tout doit être relié.", creer: || Box::new(Hashi::new()) },
        Def { nom: "➰ Boucle autour des chiffres", aide: "Clique sur les traits pour dessiner une seule boucle fermée. Chaque chiffre dit combien de ses côtés sont dans la boucle. Clic droit : croix.", creer: || Box::new(Boucle::new()) },
        Def { nom: "🔷 Tangram", aide: "Glisse les 7 pièces dans la silhouette grise. Un clic sans bouger tourne la pièce (le parallélogramme se retourne aussi).", creer: || Box::new(Tangram::new()) },
        Def { nom: "🟩 Pentominos", aide: "Glisse les pièces pour remplir la forme. Clic sans bouger : tourner. Clic droit : retourner.", creer: || Box::new(Pentominos::new()) },
        Def { nom: "🔴 Code couleur", aide: "Trouve le code de 4 couleurs en 10 essais. Noir = bonne couleur bien placée, blanc = bonne couleur mal placée.", creer: || Box::new(CodeCouleur::new()) },
        Def { nom: "🁫 Dominos", aide: "Clique un domino de ta main puis le bout de la chaîne où le poser. Pas de domino possible : pioche. Premier à 3 manches.", creer: || Box::new(Dominos::new()) },
        Def { nom: "🧊 4 en ligne en 3D", aide: "Clique une case : le pion tombe à l'étage le plus bas libre. Aligne 4 pions dans n'importe quel sens, même entre les étages.", creer: || Box::new(Puissance3D::new()) },
        Def { nom: "#️⃣ Morpion ultime", aide: "9 morpions dans un grand. La case où tu joues envoie l'ordi dans le petit morpion correspondant. Gagne 3 petits morpions alignés.", creer: || Box::new(MorpionUltime::new()) },
    ]
}

/// Place une grille de `w` × `h` cases dans un cadre et rend (x, y, taille de case).
pub fn cadre(w: usize, h: usize, x: f32, y: f32, lw: f32, lh: f32) -> (f32, f32, f32) {
    let c = (lw / w as f32).min(lh / h as f32);
    (x + (lw - c * w as f32) / 2.0, y + (lh - c * h as f32) / 2.0, c)
}

/// Case cliquée dans une grille, si le clic tombe dedans.
pub fn case_sous(e: &Entree, ox: f32, oy: f32, c: f32, w: usize, h: usize) -> Option<(usize, usize)> {
    let s = e.souris?;
    let (x, y) = ((s.x - ox) / c, (s.y - oy) / c);
    (x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h).then(|| (x as usize, y as usize))
}

pub fn bravo(t: &Toile, texte: &str) {
    t.rect(0.0, H - 34.0, L, 34.0, Color32::from_black_alpha(170));
    t.texte(L / 2.0, H - 17.0, texte, 16.0, rgb(255, 230, 120));
}

// ---------------- Tuyaux ----------------

pub struct Tuyaux {
    w: usize,
    h: usize,
    m: Vec<u8>,
    resolus: i64,
    gagne: bool,
    coups: u32,
}

fn tourne(m: u8) -> u8 {
    ((m << 1) | (m >> 3)) & 15
}

impl Tuyaux {
    pub fn new() -> Self {
        let mut t = Tuyaux { w: 6, h: 5, m: vec![], resolus: 0, gagne: false, coups: 0 };
        t.generer();
        t
    }
    fn generer(&mut self) {
        let (w, h) = (self.w, self.h);
        let mut m = vec![0u8; w * h];
        let mut vu = vec![false; w * h];
        let depart = (h / 2) * w + w / 2;
        let mut pile = vec![depart];
        vu[depart] = true;
        while let Some(&k) = pile.last() {
            let (x, y) = (k % w, k / w);
            let mut v = vec![];
            if y > 0 && !vu[k - w] { v.push((k - w, 1u8, 4u8)); }
            if x + 1 < w && !vu[k + 1] { v.push((k + 1, 2, 8)); }
            if y + 1 < h && !vu[k + w] { v.push((k + w, 4, 1)); }
            if x > 0 && !vu[k - 1] { v.push((k - 1, 8, 2)); }
            if v.is_empty() {
                pile.pop();
                continue;
            }
            let (n, a, b) = v[de(v.len())];
            m[k] |= a;
            m[n] |= b;
            vu[n] = true;
            pile.push(n);
        }
        for c in &mut m {
            for _ in 0..de(4) {
                *c = tourne(*c);
            }
        }
        self.m = m;
        self.gagne = false;
        self.coups = 0;
    }
    fn relies(&self) -> Vec<bool> {
        let (w, h) = (self.w, self.h);
        let depart = (h / 2) * w + w / 2;
        let mut ok = vec![false; w * h];
        let mut pile = vec![depart];
        ok[depart] = true;
        while let Some(k) = pile.pop() {
            let (x, y) = (k % w, k / w);
            let m = self.m[k];
            let mut essai = |n: usize, mien: u8, sien: u8| {
                if m & mien != 0 && self.m[n] & sien != 0 && !ok[n] {
                    ok[n] = true;
                    pile.push(n);
                }
            };
            if y > 0 { essai(k - w, 1, 4); }
            if x + 1 < w { essai(k + 1, 2, 8); }
            if y + 1 < h { essai(k + w, 4, 1); }
            if x > 0 { essai(k - 1, 8, 2); }
        }
        ok
    }
    fn geo(&self) -> (f32, f32, f32) {
        cadre(self.w, self.h, 20.0, 30.0, L - 40.0, H - 70.0)
    }
}

impl Jeu for Tuyaux {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.w = (self.w + 1).min(12);
            self.h = (self.h + if self.w % 2 == 0 { 1 } else { 0 }).min(9);
            self.generer();
            return;
        }
        let (ox, oy, c) = self.geo();
        if let Some((x, y)) = case_sous(e, ox, oy, c, self.w, self.h) {
            let k = y * self.w + x;
            self.m[k] = tourne(self.m[k]);
            self.coups += 1;
            if self.relies().iter().all(|b| *b) {
                self.gagne = true;
                self.resolus += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(24, 30, 40));
        let (ox, oy, c) = self.geo();
        let ok = self.relies();
        let depart = (self.h / 2) * self.w + self.w / 2;
        for k in 0..self.m.len() {
            let (x, y) = ((k % self.w) as f32, (k / self.w) as f32);
            let (px, py) = (ox + x * c, oy + y * c);
            t.rect(px + 1.0, py + 1.0, c - 2.0, c - 2.0, rgb(40, 48, 62));
            let couleur = if ok[k] { rgb(80, 190, 255) } else { gris(130) };
            let (cx, cy) = (px + c / 2.0, py + c / 2.0);
            let e = c * 0.22;
            let m = self.m[k];
            for (bit, dx, dy) in [(1u8, 0.0, -1.0), (2, 1.0, 0.0), (4, 0.0, 1.0), (8, -1.0, 0.0)] {
                if m & bit != 0 {
                    t.trait_(cx, cy, cx + dx * c / 2.0, cy + dy * c / 2.0, e, couleur);
                }
            }
            t.rond(cx, cy, e / 2.0, couleur);
            if k == depart {
                t.rond(cx, cy, c * 0.22, rgb(255, 200, 60));
            } else if m.count_ones() == 1 {
                t.rond(cx, cy, c * 0.18, if ok[k] { rgb(120, 230, 140) } else { gris(90) });
            }
        }
        t.texte(L / 2.0, 15.0, &format!("Grille {} × {} · {} coups", self.w, self.h, self.coups), 15.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Bravo, tout coule ! Clique pour une grille plus grande");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Laser et miroirs ----------------

const MW: usize = 9;
const MH: usize = 6;

pub struct Miroirs {
    /// 0 vide, 1 '/', 2 '\', 3 mur, 4 cible, 5 miroir fixe '/', 6 miroir fixe '\'
    g: Vec<u8>,
    entree: usize,
    max: usize,
    gagne: bool,
    resolus: i64,
}

impl Miroirs {
    pub fn new() -> Self {
        let mut m = Miroirs { g: vec![], entree: 0, max: 0, gagne: false, resolus: 0 };
        m.generer();
        m
    }
    fn generer(&mut self) {
        loop {
            let mut g = vec![0u8; MW * MH];
            let entree = de(MH);
            let (mut x, mut y) = (0i32, entree as i32);
            let mut dir = (1i32, 0i32);
            let mut vus = vec![(0usize, entree)];
            let mut miroirs = vec![];
            let mut pas = 0;
            let longueur = 10 + de(8);
            loop {
                pas += 1;
                if pas > 1 && rnd() < 0.3 {
                    // tourner : choisir le miroir qui donne la nouvelle direction
                    let nouv = if dir.0 != 0 { if rnd() < 0.5 { (0, 1) } else { (0, -1) } } else if rnd() < 0.5 { (1, 0) } else { (-1, 0) };
                    let m = if (dir.0 + dir.1) * (nouv.0 + nouv.1) < 0 { 1 } else { 2 };
                    let (nx, ny) = (x + nouv.0, y + nouv.1);
                    if nx >= 0 && ny >= 0 && (nx as usize) < MW && (ny as usize) < MH && !vus.contains(&(nx as usize, ny as usize)) {
                        miroirs.push((x as usize, y as usize, m));
                        dir = nouv;
                    }
                }
                let (nx, ny) = (x + dir.0, y + dir.1);
                if nx < 0 || ny < 0 || nx as usize >= MW || ny as usize >= MH || vus.contains(&(nx as usize, ny as usize)) || pas > longueur {
                    break;
                }
                x = nx;
                y = ny;
                vus.push((x as usize, y as usize));
            }
            if miroirs.len() < 2 || miroirs.iter().any(|m| m.0 == x as usize && m.1 == y as usize) {
                continue;
            }
            g[y as usize * MW + x as usize] = 4;
            // murs au hasard hors du chemin
            for _ in 0..6 {
                let k = de(MW * MH);
                if g[k] == 0 && !vus.contains(&(k % MW, k / MW)) {
                    g[k] = 3;
                }
            }
            // un miroir donné pour aider
            if miroirs.len() > 3 {
                let (mx, my, m) = miroirs.remove(de(miroirs.len()));
                g[my * MW + mx] = m + 4;
            }
            self.max = miroirs.len();
            self.g = g;
            self.entree = entree;
            self.gagne = false;
            return;
        }
    }
    /// Chemin du laser (cases traversées) et s'il touche la cible.
    fn laser(&self) -> (Vec<(usize, usize)>, bool) {
        let (mut x, mut y) = (0i32, self.entree as i32);
        let mut dir = (1i32, 0i32);
        let mut chemin = vec![];
        for _ in 0..200 {
            if x < 0 || y < 0 || x as usize >= MW || y as usize >= MH {
                break;
            }
            chemin.push((x as usize, y as usize));
            match self.g[y as usize * MW + x as usize] {
                1 | 5 => dir = (-dir.1, -dir.0),
                2 | 6 => dir = (dir.1, dir.0),
                3 => break,
                4 => return (chemin, true),
                _ => {}
            }
            x += dir.0;
            y += dir.1;
        }
        (chemin, false)
    }
    fn geo(&self) -> (f32, f32, f32) {
        cadre(MW, MH, 50.0, 30.0, L - 70.0, H - 70.0)
    }
}

impl Jeu for Miroirs {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.generer();
            return;
        }
        let (ox, oy, c) = self.geo();
        if let Some((x, y)) = case_sous(e, ox, oy, c, MW, MH) {
            let k = y * MW + x;
            let poses = self.g.iter().filter(|v| **v == 1 || **v == 2).count();
            self.g[k] = match self.g[k] {
                0 if poses < self.max => 1,
                1 => 2,
                2 => 0,
                v => v,
            };
            if self.laser().1 {
                self.gagne = true;
                self.resolus += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(14, 14, 24));
        let (ox, oy, c) = self.geo();
        for k in 0..self.g.len() {
            let (x, y) = ((k % MW) as f32, (k / MW) as f32);
            let (px, py) = (ox + x * c, oy + y * c);
            t.rect(px + 1.0, py + 1.0, c - 2.0, c - 2.0, rgb(30, 30, 46));
            let fixe = self.g[k] >= 5;
            let col = if fixe { gris(150) } else { rgb(170, 220, 255) };
            match self.g[k] {
                1 | 5 => t.trait_(px + 6.0, py + c - 6.0, px + c - 6.0, py + 6.0, 4.0, col),
                2 | 6 => t.trait_(px + 6.0, py + 6.0, px + c - 6.0, py + c - 6.0, 4.0, col),
                3 => t.rect(px + 3.0, py + 3.0, c - 6.0, c - 6.0, rgb(90, 70, 60)),
                4 => {
                    t.rond(px + c / 2.0, py + c / 2.0, c * 0.32, rgb(255, 60, 60));
                    t.rond(px + c / 2.0, py + c / 2.0, c * 0.18, Color32::WHITE);
                    t.rond(px + c / 2.0, py + c / 2.0, c * 0.08, rgb(255, 60, 60));
                }
                _ => {}
            }
        }
        let (chemin, ok) = self.laser();
        let mut pts = vec![(ox - 20.0, oy + (self.entree as f32 + 0.5) * c)];
        pts.extend(chemin.iter().map(|&(x, y)| (ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c)));
        t.ligne(&pts, 3.0, if ok { rgb(120, 255, 120) } else { rgb(255, 60, 60) });
        t.rect(ox - 40.0, oy + self.entree as f32 * c + c * 0.25, 22.0, c * 0.5, gris(160));
        let poses = self.g.iter().filter(|v| **v == 1 || **v == 2).count();
        t.texte(L / 2.0, 15.0, &format!("Miroirs posés {}/{}", poses, self.max), 15.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Cible touchée ! Clique pour la suivante");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Nonogrammes en couleurs ----------------

const NN: usize = 10;

pub struct Nonogramme {
    sol: Vec<u8>,
    jeu: Vec<u8>, // 0 vide, 1-2 couleur, 9 croix
    couleur: u8,
    gagne: bool,
    resolus: i64,
    palette: [Color32; 2],
}

fn indices(v: &[u8]) -> Vec<(usize, u8)> {
    let mut r: Vec<(usize, u8)> = vec![];
    let mut prec = 0;
    for &c in v {
        let c = if c == 9 { 0 } else { c };
        if c != 0 {
            if c == prec {
                r.last_mut().unwrap().0 += 1;
            } else {
                r.push((1, c));
            }
        }
        prec = c;
    }
    r
}

impl Nonogramme {
    pub fn new() -> Self {
        let mut n = Nonogramme { sol: vec![], jeu: vec![], couleur: 1, gagne: false, resolus: 0, palette: [rgb(230, 70, 90), rgb(60, 140, 230)] };
        n.generer();
        n
    }
    fn generer(&mut self) {
        let mut g = vec![0u8; NN * NN];
        for c in &mut g {
            *c = (rnd() < 0.55) as u8;
        }
        // lissage façon automate, puis symétrie gauche-droite
        for _ in 0..2 {
            let a = g.clone();
            for y in 0..NN {
                for x in 0..NN {
                    let mut n = 0;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                            if xx >= 0 && yy >= 0 && (xx as usize) < NN && (yy as usize) < NN {
                                n += a[yy as usize * NN + xx as usize] as i32;
                            }
                        }
                    }
                    g[y * NN + x] = (n >= 5) as u8;
                }
            }
        }
        for y in 0..NN {
            for x in NN / 2..NN {
                g[y * NN + x] = g[y * NN + NN - 1 - x];
            }
        }
        // deuxième couleur en bandes
        let bande = de(NN - 3) + 2;
        for y in bande..(bande + 2 + de(3)).min(NN) {
            for x in 0..NN {
                if g[y * NN + x] == 1 {
                    g[y * NN + x] = 2;
                }
            }
        }
        if g.iter().filter(|c| **c != 0).count() < 25 {
            return self.generer();
        }
        let p = [[rgb(230, 70, 90), rgb(60, 140, 230)], [rgb(60, 170, 90), rgb(250, 190, 40)], [rgb(150, 90, 220), rgb(250, 120, 60)]];
        self.palette = p[de(3)];
        self.sol = g;
        self.jeu = vec![0; NN * NN];
        self.gagne = false;
    }
    fn ligne(v: &[u8], y: usize) -> Vec<u8> {
        v[y * NN..(y + 1) * NN].to_vec()
    }
    fn colonne(v: &[u8], x: usize) -> Vec<u8> {
        (0..NN).map(|y| v[y * NN + x]).collect()
    }
    fn geo() -> (f32, f32, f32) {
        (230.0, 110.0, 26.0)
    }
}

impl Jeu for Nonogramme {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        if let Some(d) = e.chiffre() {
            if d == 1 || d == 2 {
                self.couleur = d;
            }
        }
        let (ox, oy, c) = Self::geo();
        if e.clic {
            if let Some(s) = e.souris {
                for k in 0..2u8 {
                    if dans(s.x, s.y, 20.0 + k as f32 * 60.0, 330.0, 50.0, 40.0) {
                        self.couleur = k + 1;
                    }
                }
            }
        }
        if let Some((x, y)) = case_sous(e, ox, oy, c, NN, NN) {
            let k = y * NN + x;
            if e.clic {
                self.jeu[k] = if self.jeu[k] == self.couleur { 0 } else { self.couleur };
            } else if e.clic_droit {
                self.jeu[k] = if self.jeu[k] == 9 { 0 } else { 9 };
            }
            if e.clic || e.clic_droit {
                let ok = (0..NN).all(|i| indices(&Self::ligne(&self.jeu, i)) == indices(&Self::ligne(&self.sol, i)) && indices(&Self::colonne(&self.jeu, i)) == indices(&Self::colonne(&self.sol, i)));
                if ok {
                    self.gagne = true;
                    self.resolus += 1;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 242, 235));
        let (ox, oy, c) = Self::geo();
        let coul = |k: u8| if k == 0 { Color32::WHITE } else { self.palette[(k - 1) as usize] };
        for i in 0..NN {
            let li = indices(&Self::ligne(&self.sol, i));
            let ok_l = indices(&Self::ligne(&self.jeu, i)) == li;
            for (j, (n, k)) in li.iter().rev().enumerate() {
                t.texte(ox - 12.0 - j as f32 * 16.0, oy + (i as f32 + 0.5) * c, &n.to_string(), 14.0, if ok_l { gris(170) } else { coul(*k) });
            }
            let co = indices(&Self::colonne(&self.sol, i));
            let ok_c = indices(&Self::colonne(&self.jeu, i)) == co;
            for (j, (n, k)) in co.iter().rev().enumerate() {
                t.texte(ox + (i as f32 + 0.5) * c, oy - 10.0 - j as f32 * 15.0, &n.to_string(), 14.0, if ok_c { gris(170) } else { coul(*k) });
            }
        }
        for y in 0..NN {
            for x in 0..NN {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                let v = self.jeu[y * NN + x];
                t.rect(px, py, c - 1.0, c - 1.0, if v == 9 || v == 0 { Color32::WHITE } else { coul(v) });
                if v == 9 {
                    t.trait_(px + 6.0, py + 6.0, px + c - 7.0, py + c - 7.0, 1.5, gris(150));
                    t.trait_(px + c - 7.0, py + 6.0, px + 6.0, py + c - 7.0, 1.5, gris(150));
                }
            }
        }
        for k in 0..=NN {
            let e = if k % 5 == 0 { 2.0 } else { 0.5 };
            t.trait_(ox + k as f32 * c, oy, ox + k as f32 * c, oy + NN as f32 * c, e, gris(60));
            t.trait_(ox, oy + k as f32 * c, ox + NN as f32 * c, oy + k as f32 * c, e, gris(60));
        }
        for k in 0..2u8 {
            t.rect_rond(20.0 + k as f32 * 60.0, 330.0, 50.0, 40.0, 6.0, self.palette[k as usize]);
            if self.couleur == k + 1 {
                t.cadre(17.0 + k as f32 * 60.0, 327.0, 56.0, 46.0, 3.0, gris(30));
            }
        }
        if self.gagne {
            bravo(t, "Dessin trouvé ! Clique pour un autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Kakuro ----------------

const KN: usize = 8;

pub struct Kakuro {
    blanc: Vec<bool>,
    sol: Vec<u8>,
    jeu: Vec<u8>,
    choisie: Option<usize>,
    gagne: bool,
    resolus: i64,
}

impl Kakuro {
    pub fn new() -> Self {
        let mut k = Kakuro { blanc: vec![], sol: vec![], jeu: vec![], choisie: None, gagne: false, resolus: 0 };
        k.generer();
        k
    }
    fn runs(blanc: &[bool]) -> Vec<Vec<usize>> {
        let mut r = vec![];
        for y in 0..KN {
            let mut cur = vec![];
            for x in 0..=KN {
                if x < KN && blanc[y * KN + x] {
                    cur.push(y * KN + x);
                } else if !cur.is_empty() {
                    r.push(std::mem::take(&mut cur));
                }
            }
        }
        for x in 0..KN {
            let mut cur = vec![];
            for y in 0..=KN {
                if y < KN && blanc[y * KN + x] {
                    cur.push(y * KN + x);
                } else if !cur.is_empty() {
                    r.push(std::mem::take(&mut cur));
                }
            }
        }
        r
    }
    fn remplir(k: usize, blanc: &[bool], runs: &[Vec<usize>], sol: &mut Vec<u8>, essais: &mut u32) -> bool {
        *essais += 1;
        if *essais > 20000 {
            return false;
        }
        if k == KN * KN {
            return true;
        }
        if !blanc[k] {
            return Self::remplir(k + 1, blanc, runs, sol, essais);
        }
        let mut chiffres: Vec<u8> = (1..=9).collect();
        for i in (1..9).rev() {
            chiffres.swap(i, de(i + 1));
        }
        for d in chiffres {
            if runs.iter().filter(|r| r.contains(&k)).all(|r| r.iter().all(|&c| sol[c] != d)) {
                sol[k] = d;
                if Self::remplir(k + 1, blanc, runs, sol, essais) {
                    return true;
                }
                sol[k] = 0;
            }
        }
        false
    }
    fn generer(&mut self) {
        loop {
            let mut blanc = vec![false; KN * KN];
            for y in 1..KN {
                for x in 1..KN {
                    blanc[y * KN + x] = rnd() < 0.75;
                }
            }
            // supprimer les cases seules
            let runs = Self::runs(&blanc);
            let mut ok = true;
            for k in 0..KN * KN {
                if blanc[k] {
                    let dans_runs: Vec<&Vec<usize>> = runs.iter().filter(|r| r.contains(&k)).collect();
                    if dans_runs.iter().any(|r| r.len() < 2) {
                        blanc[k] = false;
                    }
                }
            }
            let runs = Self::runs(&blanc);
            if runs.iter().any(|r| r.len() < 2 || r.len() > 7) || blanc.iter().filter(|b| **b).count() < 22 {
                ok = false;
            }
            for k in 0..KN * KN {
                if blanc[k] && runs.iter().filter(|r| r.contains(&k)).count() < 2 {
                    ok = false;
                }
            }
            if !ok {
                continue;
            }
            let mut sol = vec![0u8; KN * KN];
            let mut essais = 0;
            if Self::remplir(0, &blanc, &runs, &mut sol, &mut essais) {
                self.blanc = blanc;
                self.sol = sol;
                self.jeu = vec![0; KN * KN];
                self.gagne = false;
                self.choisie = None;
                return;
            }
        }
    }
    fn geo() -> (f32, f32, f32) {
        cadre(KN, KN, 60.0, 15.0, 380.0, 370.0)
    }
    /// Somme du groupe horizontal qui commence à droite de `k`, et du groupe vertical en dessous.
    fn sommes(&self, k: usize) -> (Option<u32>, Option<u32>) {
        let (x, y) = (k % KN, k / KN);
        let mut h = None;
        if x + 1 < KN && self.blanc[k + 1] {
            let mut s = 0;
            let mut i = k + 1;
            while i % KN != 0 && self.blanc[i] {
                s += self.sol[i] as u32;
                i += 1;
            }
            h = Some(s);
        }
        let mut v = None;
        if y + 1 < KN && self.blanc[k + KN] {
            let mut s = 0;
            let mut i = k + KN;
            while i < KN * KN && self.blanc[i] {
                s += self.sol[i] as u32;
                i += KN;
            }
            v = Some(s);
        }
        (h, v)
    }
    fn verifier(&mut self) {
        let runs = Self::runs(&self.blanc);
        let ok = runs.iter().all(|r| {
            let somme: u32 = r.iter().map(|&c| self.jeu[c] as u32).sum();
            let voulue: u32 = r.iter().map(|&c| self.sol[c] as u32).sum();
            let mut vus = [false; 10];
            somme == voulue && r.iter().all(|&c| {
                let d = self.jeu[c] as usize;
                let neuf = d > 0 && !vus[d];
                vus[d] = true;
                neuf
            })
        });
        if ok {
            self.gagne = true;
            self.resolus += 1;
        }
    }
}

impl Jeu for Kakuro {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        let (ox, oy, c) = Self::geo();
        if e.clic {
            if let Some((x, y)) = case_sous(e, ox, oy, c, KN, KN) {
                let k = y * KN + x;
                self.choisie = self.blanc[k].then_some(k);
            }
            if let Some(s) = e.souris {
                for d in 1..=9u8 {
                    let (bx, by) = (480.0 + ((d - 1) % 3) as f32 * 46.0, 100.0 + ((d - 1) / 3) as f32 * 46.0);
                    if dans(s.x, s.y, bx, by, 42.0, 42.0) {
                        if let Some(k) = self.choisie {
                            self.jeu[k] = d;
                            self.verifier();
                        }
                    }
                }
                if dans(s.x, s.y, 480.0, 240.0, 134.0, 36.0) {
                    if let Some(k) = self.choisie {
                        self.jeu[k] = 0;
                    }
                }
            }
        }
        if let Some(k) = self.choisie {
            if let Some(d) = e.chiffre() {
                self.jeu[k] = d;
                self.verifier();
            }
            if e.efface {
                self.jeu[k] = 0;
            }
            let (x, y) = (k % KN, k / KN);
            let m = e.solo;
            let (dx, dy): (i32, i32) = if m.appui[0] { (-1, 0) } else if m.appui[1] { (1, 0) } else if m.appui[2] { (0, -1) } else if m.appui[3] { (0, 1) } else { (0, 0) };
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if (dx, dy) != (0, 0) && nx >= 0 && ny >= 0 && (nx as usize) < KN && (ny as usize) < KN && self.blanc[ny as usize * KN + nx as usize] {
                self.choisie = Some(ny as usize * KN + nx as usize);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(230, 230, 236));
        let (ox, oy, c) = Self::geo();
        for k in 0..KN * KN {
            let (px, py) = (ox + (k % KN) as f32 * c, oy + (k / KN) as f32 * c);
            if self.blanc[k] {
                t.rect(px, py, c - 1.0, c - 1.0, if self.choisie == Some(k) { rgb(255, 240, 160) } else { Color32::WHITE });
                if self.jeu[k] > 0 {
                    t.texte(px + c / 2.0, py + c / 2.0, &self.jeu[k].to_string(), c * 0.55, rgb(30, 60, 160));
                }
            } else {
                t.rect(px, py, c - 1.0, c - 1.0, gris(60));
                let (h, v) = self.sommes(k);
                if h.is_some() || v.is_some() {
                    t.trait_(px, py, px + c - 1.0, py + c - 1.0, 1.0, gris(140));
                }
                if let Some(h) = h {
                    t.texte(px + c * 0.7, py + c * 0.3, &h.to_string(), c * 0.3, Color32::WHITE);
                }
                if let Some(v) = v {
                    t.texte(px + c * 0.3, py + c * 0.72, &v.to_string(), c * 0.3, Color32::WHITE);
                }
            }
        }
        for d in 1..=9u8 {
            let (bx, by) = (480.0 + ((d - 1) % 3) as f32 * 46.0, 100.0 + ((d - 1) / 3) as f32 * 46.0);
            t.rect_rond(bx, by, 42.0, 42.0, 6.0, rgb(70, 90, 140));
            t.texte(bx + 21.0, by + 21.0, &d.to_string(), 20.0, Color32::WHITE);
        }
        t.rect_rond(480.0, 240.0, 134.0, 36.0, 6.0, rgb(140, 70, 70));
        t.texte(547.0, 258.0, "Effacer", 16.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Toutes les sommes sont justes ! Clique pour une autre grille");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Ponts entre îles ----------------

const HW: usize = 9;
const HH: usize = 7;

pub struct Hashi {
    iles: Vec<(usize, usize, u8)>,
    ponts: Vec<(usize, usize, u8)>,
    choisie: Option<usize>,
    gagne: bool,
    resolus: i64,
}

impl Hashi {
    pub fn new() -> Self {
        let mut h = Hashi { iles: vec![], ponts: vec![], choisie: None, gagne: false, resolus: 0 };
        h.generer();
        h
    }
    fn croise(ponts: &[(usize, usize, u8)], iles: &[(usize, usize, u8)], a: usize, b: usize) -> bool {
        let (ax, ay) = (iles[a].0 as i32, iles[a].1 as i32);
        let (bx, by) = (iles[b].0 as i32, iles[b].1 as i32);
        for &(c, d, n) in ponts {
            if n == 0 || (c == a && d == b) || (c == b && d == a) {
                continue;
            }
            let (cx, cy) = (iles[c].0 as i32, iles[c].1 as i32);
            let (dx, dy) = (iles[d].0 as i32, iles[d].1 as i32);
            if ay == by && cx == dx {
                let (x1, x2) = (ax.min(bx), ax.max(bx));
                let (y1, y2) = (cy.min(dy), cy.max(dy));
                if cx > x1 && cx < x2 && ay > y1 && ay < y2 {
                    return true;
                }
            }
            if ax == bx && cy == dy {
                let (y1, y2) = (ay.min(by), ay.max(by));
                let (x1, x2) = (cx.min(dx), cx.max(dx));
                if ax > x1 && ax < x2 && cy > y1 && cy < y2 {
                    return true;
                }
            }
        }
        false
    }
    /// Deux îles alignées sans île entre elles.
    fn voisines(&self, a: usize, b: usize) -> bool {
        let (ax, ay, _) = self.iles[a];
        let (bx, by, _) = self.iles[b];
        if a == b || (ax != bx && ay != by) {
            return false;
        }
        !self.iles.iter().enumerate().any(|(k, &(x, y, _))| {
            k != a && k != b && ((ay == by && y == ay && x > ax.min(bx) && x < ax.max(bx)) || (ax == bx && x == ax && y > ay.min(by) && y < ay.max(by)))
        })
    }
    fn generer(&mut self) {
        let n = 8 + de(5);
        'essai: loop {
            let mut iles: Vec<(usize, usize, u8)> = vec![(de(HW), de(HH), 0)];
            let mut ponts: Vec<(usize, usize, u8)> = vec![];
            let mut tentatives = 0;
            while iles.len() < n {
                tentatives += 1;
                if tentatives > 2000 {
                    continue 'essai;
                }
                let a = de(iles.len());
                let (ax, ay, _) = iles[a];
                let (dx, dy) = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)][de(4)];
                let l = 2 + de(3) as i32;
                let (nx, ny) = (ax as i32 + dx * l, ay as i32 + dy * l);
                if nx < 0 || ny < 0 || nx as usize >= HW || ny as usize >= HH {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                // pas d'île sur le chemin ni collée à la nouvelle
                let libre = (1..=l).all(|i| {
                    let (x, y) = ((ax as i32 + dx * i) as usize, (ay as i32 + dy * i) as usize);
                    !iles.iter().any(|il| il.0 == x && il.1 == y)
                }) && !iles.iter().any(|il| (il.0 as i32 - nx as i32).abs() + (il.1 as i32 - ny as i32).abs() == 1);
                if !libre {
                    continue;
                }
                iles.push((nx, ny, 0));
                let b = iles.len() - 1;
                if Self::croise(&ponts, &iles, a, b) {
                    iles.pop();
                    continue;
                }
                ponts.push((a, b, 1 + (rnd() < 0.4) as u8));
            }
            for &(a, b, c) in &ponts {
                iles[a].2 += c;
                iles[b].2 += c;
            }
            self.iles = iles;
            self.ponts = vec![];
            self.gagne = false;
            self.choisie = None;
            return;
        }
    }
    fn degre(&self, i: usize) -> u8 {
        self.ponts.iter().filter(|p| p.0 == i || p.1 == i).map(|p| p.2).sum()
    }
    fn verifier(&mut self) {
        if (0..self.iles.len()).any(|i| self.degre(i) != self.iles[i].2) {
            return;
        }
        let mut vu = vec![false; self.iles.len()];
        let mut pile = vec![0];
        vu[0] = true;
        while let Some(i) = pile.pop() {
            for p in &self.ponts {
                if p.2 > 0 {
                    for (u, v) in [(p.0, p.1), (p.1, p.0)] {
                        if u == i && !vu[v] {
                            vu[v] = true;
                            pile.push(v);
                        }
                    }
                }
            }
        }
        if vu.iter().all(|v| *v) {
            self.gagne = true;
            self.resolus += 1;
        }
    }
    fn geo() -> (f32, f32, f32) {
        cadre(HW, HH, 20.0, 30.0, L - 40.0, H - 70.0)
    }
}

impl Jeu for Hashi {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.generer();
            return;
        }
        let (ox, oy, c) = Self::geo();
        let Some(s) = e.souris else { return };
        let ile = self.iles.iter().position(|&(x, y, _)| dist((s.x, s.y), (ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c)) < c * 0.45);
        match (self.choisie, ile) {
            (Some(a), Some(b)) if a != b && self.voisines(a, b) => {
                let k = self.ponts.iter().position(|p| (p.0 == a && p.1 == b) || (p.0 == b && p.1 == a));
                match k {
                    Some(k) => {
                        self.ponts[k].2 = (self.ponts[k].2 + 1) % 3;
                        if self.ponts[k].2 == 0 {
                            self.ponts.remove(k);
                        }
                    }
                    None => {
                        if !Self::croise(&self.ponts, &self.iles, a, b) {
                            self.ponts.push((a, b, 1));
                        }
                    }
                }
                self.choisie = None;
                self.verifier();
            }
            (_, Some(b)) => self.choisie = if self.choisie == Some(b) { None } else { Some(b) },
            _ => self.choisie = None,
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 110, 160));
        let (ox, oy, c) = Self::geo();
        let centre = |i: usize| (ox + (self.iles[i].0 as f32 + 0.5) * c, oy + (self.iles[i].1 as f32 + 0.5) * c);
        for &(a, b, n) in &self.ponts {
            let (pa, pb) = (centre(a), centre(b));
            if n == 1 {
                t.trait_(pa.0, pa.1, pb.0, pb.1, 4.0, rgb(160, 110, 60));
            } else {
                let (nx, ny) = if pa.0 == pb.0 { (5.0, 0.0) } else { (0.0, 5.0) };
                t.trait_(pa.0 - nx, pa.1 - ny, pb.0 - nx, pb.1 - ny, 3.0, rgb(160, 110, 60));
                t.trait_(pa.0 + nx, pa.1 + ny, pb.0 + nx, pb.1 + ny, 3.0, rgb(160, 110, 60));
            }
        }
        for (i, il) in self.iles.iter().enumerate() {
            let (x, y) = centre(i);
            let d = self.degre(i);
            let col = if d == il.2 { rgb(120, 200, 110) } else if d > il.2 { rgb(230, 90, 80) } else { rgb(240, 220, 160) };
            t.rond(x, y, c * 0.38, col);
            if self.choisie == Some(i) {
                t.cercle(x, y, c * 0.45, 3.0, rgb(255, 255, 0));
            }
            t.texte(x, y, &il.2.to_string(), c * 0.4, gris(30));
        }
        if self.gagne {
            bravo(t, "Toutes les îles sont reliées ! Clique pour un autre archipel");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Boucle autour des chiffres ----------------

const BW: usize = 7;
const BH: usize = 6;

pub struct Boucle {
    indices: Vec<Option<u8>>,
    /// traits horizontaux (BH + 1) × BW, verticaux BH × (BW + 1) : 0 rien, 1 trait, 2 croix
    h: Vec<u8>,
    v: Vec<u8>,
    gagne: bool,
    resolus: i64,
}

impl Boucle {
    pub fn new() -> Self {
        let mut b = Boucle { indices: vec![], h: vec![], v: vec![], gagne: false, resolus: 0 };
        b.generer();
        b
    }
    fn generer(&mut self) {
        loop {
            let mut r = vec![false; BW * BH];
            r[(BH / 2) * BW + BW / 2] = true;
            let cible = BW * BH * 2 / 5 + de(6);
            let mut n = 1;
            let mut essais = 0;
            while n < cible && essais < 3000 {
                essais += 1;
                let k = de(BW * BH);
                if r[k] {
                    continue;
                }
                let (x, y) = (k % BW, k / BW);
                let voisin = (y > 0 && r[k - BW]) || (y + 1 < BH && r[k + BW]) || (x > 0 && r[k - 1]) || (x + 1 < BW && r[k + 1]);
                if !voisin {
                    continue;
                }
                r[k] = true;
                if !Self::simple(&r) {
                    r[k] = false;
                    continue;
                }
                n += 1;
            }
            // indices = nombre de côtés de la case sur le bord de la région
            let dedans = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < BW && (y as usize) < BH && r[y as usize * BW + x as usize];
            let mut ind = vec![];
            for y in 0..BH as i32 {
                for x in 0..BW as i32 {
                    let moi = dedans(x, y);
                    let n = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().filter(|(dx, dy)| dedans(x + dx, y + dy) != moi).count() as u8;
                    ind.push(if rnd() < 0.72 { Some(n) } else { None });
                }
            }
            if n < 8 {
                continue;
            }
            self.indices = ind;
            self.h = vec![0; (BH + 1) * BW];
            self.v = vec![0; BH * (BW + 1)];
            self.gagne = false;
            return;
        }
    }
    /// Région sans trou et sans coin pincé (sinon la boucle ne serait pas unique et simple).
    fn simple(r: &[bool]) -> bool {
        let get = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < BW && (y as usize) < BH && r[y as usize * BW + x as usize];
        for y in -1..BH as i32 {
            for x in -1..BW as i32 {
                let (a, b, c, d) = (get(x, y), get(x + 1, y), get(x, y + 1), get(x + 1, y + 1));
                if (a && d && !b && !c) || (b && c && !a && !d) {
                    return false;
                }
            }
        }
        // les cases dehors doivent toucher le bord
        let mut vu = vec![false; BW * BH];
        let mut pile: Vec<usize> = (0..BW * BH).filter(|&k| !r[k] && (k % BW == 0 || k % BW == BW - 1 || k / BW == 0 || k / BW == BH - 1)).collect();
        for &k in &pile {
            vu[k] = true;
        }
        while let Some(k) = pile.pop() {
            let (x, y) = (k % BW, k / BW);
            let mut v = vec![];
            if y > 0 { v.push(k - BW); }
            if y + 1 < BH { v.push(k + BW); }
            if x > 0 { v.push(k - 1); }
            if x + 1 < BW { v.push(k + 1); }
            for n in v {
                if !r[n] && !vu[n] {
                    vu[n] = true;
                    pile.push(n);
                }
            }
        }
        (0..BW * BH).all(|k| r[k] || vu[k])
    }
    fn cotes(&self, x: usize, y: usize) -> u8 {
        (self.h[y * BW + x] == 1) as u8 + (self.h[(y + 1) * BW + x] == 1) as u8 + (self.v[y * (BW + 1) + x] == 1) as u8 + (self.v[y * (BW + 1) + x + 1] == 1) as u8
    }
    fn verifier(&mut self) {
        for y in 0..BH {
            for x in 0..BW {
                if let Some(n) = self.indices[y * BW + x] {
                    if self.cotes(x, y) != n {
                        return;
                    }
                }
            }
        }
        // chaque point a 0 ou 2 traits, et une seule boucle
        let mut aretes: Vec<((usize, usize), (usize, usize))> = vec![];
        for y in 0..=BH {
            for x in 0..BW {
                if self.h[y * BW + x] == 1 {
                    aretes.push(((x, y), (x + 1, y)));
                }
            }
        }
        for y in 0..BH {
            for x in 0..=BW {
                if self.v[y * (BW + 1) + x] == 1 {
                    aretes.push(((x, y), (x, y + 1)));
                }
            }
        }
        if aretes.is_empty() {
            return;
        }
        let mut degre = std::collections::HashMap::new();
        for (a, b) in &aretes {
            *degre.entry(*a).or_insert(0) += 1;
            *degre.entry(*b).or_insert(0) += 1;
        }
        if degre.values().any(|d| *d != 2) {
            return;
        }
        let mut vu = vec![false; aretes.len()];
        let mut pile = vec![aretes[0].0];
        let mut points = std::collections::HashSet::new();
        points.insert(aretes[0].0);
        while let Some(p) = pile.pop() {
            for (i, (a, b)) in aretes.iter().enumerate() {
                if !vu[i] && (*a == p || *b == p) {
                    vu[i] = true;
                    let autre = if *a == p { *b } else { *a };
                    if points.insert(autre) {
                        pile.push(autre);
                    }
                }
            }
        }
        if vu.iter().all(|v| *v) {
            self.gagne = true;
            self.resolus += 1;
        }
    }
    fn geo() -> (f32, f32, f32) {
        cadre(BW, BH, 40.0, 30.0, L - 80.0, H - 80.0)
    }
}

impl Jeu for Boucle {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        if !e.clic && !e.clic_droit {
            return;
        }
        let Some(s) = e.souris else { return };
        let (ox, oy, c) = Self::geo();
        let (fx, fy) = ((s.x - ox) / c, (s.y - oy) / c);
        // trait le plus proche
        let (rx, ry) = (fx.round(), fy.round());
        let dh = (fy - ry).abs();
        let dv = (fx - rx).abs();
        let val = if e.clic { 1 } else { 2 };
        if dh < dv && dh < 0.3 && ry >= 0.0 && ry as usize <= BH && fx >= 0.0 && (fx as usize) < BW {
            let k = ry as usize * BW + fx as usize;
            self.h[k] = if self.h[k] == val { 0 } else { val };
        } else if dv < 0.3 && rx >= 0.0 && rx as usize <= BW && fy >= 0.0 && (fy as usize) < BH {
            let k = fy as usize * (BW + 1) + rx as usize;
            self.v[k] = if self.v[k] == val { 0 } else { val };
        }
        self.verifier();
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 248, 240));
        let (ox, oy, c) = Self::geo();
        for y in 0..BH {
            for x in 0..BW {
                if let Some(n) = self.indices[y * BW + x] {
                    let ok = self.cotes(x, y) == n;
                    t.texte(ox + (x as f32 + 0.5) * c, oy + (y as f32 + 0.5) * c, &n.to_string(), c * 0.45, if ok { gris(170) } else { gris(30) });
                }
            }
        }
        for y in 0..=BH {
            for x in 0..BW {
                let (x1, y1) = (ox + x as f32 * c, oy + y as f32 * c);
                match self.h[y * BW + x] {
                    1 => t.trait_(x1, y1, x1 + c, y1, 5.0, rgb(40, 90, 200)),
                    2 => t.texte(x1 + c / 2.0, y1, "×", 12.0, rgb(200, 80, 80)),
                    _ => {}
                }
            }
        }
        for y in 0..BH {
            for x in 0..=BW {
                let (x1, y1) = (ox + x as f32 * c, oy + y as f32 * c);
                match self.v[y * (BW + 1) + x] {
                    1 => t.trait_(x1, y1, x1, y1 + c, 5.0, rgb(40, 90, 200)),
                    2 => t.texte(x1, y1 + c / 2.0, "×", 12.0, rgb(200, 80, 80)),
                    _ => {}
                }
            }
        }
        for y in 0..=BH {
            for x in 0..=BW {
                t.rond(ox + x as f32 * c, oy + y as f32 * c, 3.0, gris(40));
            }
        }
        if self.gagne {
            bravo(t, "Boucle parfaite ! Clique pour une autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Tangram ----------------

/// Les 7 pièces dans un carré de 4 × 4.
const TANS: [&[(i32, i32)]; 7] = [
    &[(0, 0), (2, 2), (0, 4)],
    &[(0, 0), (4, 0), (2, 2)],
    &[(4, 0), (4, 2), (3, 1)],
    &[(3, 1), (4, 2), (3, 3), (2, 2)],
    &[(2, 2), (3, 3), (1, 3)],
    &[(4, 4), (2, 4), (4, 2)],
    &[(0, 4), (1, 3), (3, 3), (2, 4)],
];

const TAN_COUL: [Color32; 7] = [
    Color32::from_rgb(230, 80, 90),
    Color32::from_rgb(250, 170, 50),
    Color32::from_rgb(250, 220, 70),
    Color32::from_rgb(90, 200, 110),
    Color32::from_rgb(60, 180, 220),
    Color32::from_rgb(90, 110, 230),
    Color32::from_rgb(190, 100, 220),
];

/// Pièce tournée de `r` quarts de tour (et retournée si `r >= 4`), recalée à 0.
fn tan_forme(i: usize, r: u8) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = TANS[i].iter().map(|&(x, y)| if r >= 4 { (-x, y) } else { (x, y) }).collect();
    for _ in 0..r % 4 {
        v = v.into_iter().map(|(x, y)| (-y, x)).collect();
    }
    let mx = v.iter().map(|p| p.0).min().unwrap();
    let my = v.iter().map(|p| p.1).min().unwrap();
    v.into_iter().map(|(x, y)| (x - mx, y - my)).collect()
}

fn dans_poly(p: (f32, f32), poly: &[(f32, f32)]) -> bool {
    let mut dedans = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            dedans = !dedans;
        }
    }
    dedans
}

/// Petits triangles (quarts de carré unité) couverts par une pièce placée en (px, py).
fn tan_morceaux(i: usize, r: u8, px: i32, py: i32) -> Vec<(i32, i32, u8)> {
    let f: Vec<(f32, f32)> = tan_forme(i, r).iter().map(|&(x, y)| ((x + px) as f32, (y + py) as f32)).collect();
    let mut v = vec![];
    for y in py - 1..py + 5 {
        for x in px - 1..px + 5 {
            for (q, (dx, dy)) in [(0.5, 0.25), (0.75, 0.5), (0.5, 0.75), (0.25, 0.5)].iter().enumerate() {
                if dans_poly((x as f32 + dx, y as f32 + dy), &f) {
                    v.push((x, y, q as u8));
                }
            }
        }
    }
    v
}

pub struct Tangram {
    silhouette: std::collections::HashSet<(i32, i32, u8)>,
    decal: (i32, i32),
    pieces: [(f32, f32, u8); 7],
    prise: Option<(usize, f32, f32, bool)>,
    gagne: bool,
    resolus: i64,
}

const TU: f32 = 20.0;

impl Tangram {
    pub fn new() -> Self {
        let mut t = Tangram { silhouette: Default::default(), decal: (0, 0), pieces: [(0.0, 0.0, 0); 7], prise: None, gagne: false, resolus: 0 };
        t.generer();
        t
    }
    fn generer(&mut self) {
        'essai: loop {
            let mut couvert: std::collections::HashSet<(i32, i32, u8)> = Default::default();
            let mut ordre: Vec<usize> = (0..7).collect();
            for i in (1..7).rev() {
                ordre.swap(i, de(i + 1));
            }
            for (n, &i) in ordre.iter().enumerate() {
                let mut ok = false;
                for _ in 0..300 {
                    let r = de(if i == 6 { 8 } else { 4 }) as u8;
                    let (px, py) = if n == 0 { (4, 3) } else { (de(10) as i32, de(8) as i32) };
                    let m = tan_morceaux(i, r, px, py);
                    if m.iter().any(|p| couvert.contains(p)) || m.iter().any(|p| p.0 < 0 || p.1 < 0 || p.0 >= 13 || p.1 >= 12) {
                        continue;
                    }
                    // doit toucher les pièces déjà posées par un côté (pas juste un coin)
                    let touche = n == 0 || m.iter().any(|&(x, y, q)| {
                        let voisins: [(i32, i32, u8); 3] = match q {
                            0 => [(x, y, 1), (x, y, 3), (x, y - 1, 2)],
                            1 => [(x, y, 0), (x, y, 2), (x + 1, y, 3)],
                            2 => [(x, y, 1), (x, y, 3), (x, y + 1, 0)],
                            _ => [(x, y, 0), (x, y, 2), (x - 1, y, 1)],
                        };
                        voisins.iter().any(|v| couvert.contains(v))
                    });
                    if !touche {
                        continue;
                    }
                    couvert.extend(m);
                    ok = true;
                    break;
                }
                if !ok {
                    continue 'essai;
                }
            }
            self.silhouette = couvert;
            break;
        }
        let maxx = self.silhouette.iter().map(|p| p.0).max().unwrap_or(0);
        let maxy = self.silhouette.iter().map(|p| p.1).max().unwrap_or(0);
        let minx = self.silhouette.iter().map(|p| p.0).min().unwrap_or(0);
        let miny = self.silhouette.iter().map(|p| p.1).min().unwrap_or(0);
        // silhouette centrée à droite
        self.decal = (14 + (13 - (maxx - minx + 1)) / 2 - minx, 1 + (18 - (maxy - miny + 1)) / 2 - miny);
        for i in 0..7 {
            self.pieces[i] = (((i % 2) * 5) as f32 + 0.5, ((i / 2) * 4) as f32 + 0.5, 0);
        }
        self.gagne = false;
    }
    fn place(&self, i: usize) -> (i32, i32) {
        (self.pieces[i].0.round() as i32, self.pieces[i].1.round() as i32)
    }
    fn verifier(&mut self) {
        let mut tout: Vec<(i32, i32, u8)> = vec![];
        for i in 0..7 {
            let (x, y) = self.place(i);
            tout.extend(tan_morceaux(i, self.pieces[i].2, x - self.decal.0, y - self.decal.1));
        }
        let set: std::collections::HashSet<(i32, i32, u8)> = tout.iter().copied().collect();
        if set.len() == tout.len() && set == self.silhouette {
            self.gagne = true;
            self.resolus += 1;
        }
    }
}

impl Jeu for Tangram {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        let Some(s) = e.souris else { return };
        let (gx, gy) = (s.x / TU, s.y / TU);
        if e.clic {
            for i in (0..7).rev() {
                let (x, y) = (self.pieces[i].0, self.pieces[i].1);
                let f: Vec<(f32, f32)> = tan_forme(i, self.pieces[i].2).iter().map(|&(a, b)| (a as f32 + x, b as f32 + y)).collect();
                if dans_poly((gx, gy), &f) {
                    self.prise = Some((i, gx - x, gy - y, false));
                    break;
                }
            }
        }
        if let Some((i, dx, dy, bouge)) = &mut self.prise {
            let (nx, ny) = (gx - *dx, gy - *dy);
            if (nx - self.pieces[*i].0).abs() + (ny - self.pieces[*i].1).abs() > 0.2 {
                *bouge = true;
            }
            if *bouge {
                self.pieces[*i].0 = nx;
                self.pieces[*i].1 = ny;
            }
            if !e.tenu {
                let i = *i;
                if !*bouge {
                    let r = self.pieces[i].2;
                    self.pieces[i].2 = if i == 6 { (r + 1) % 8 } else { (r + 1) % 4 };
                }
                self.pieces[i].0 = self.pieces[i].0.round();
                self.pieces[i].1 = self.pieces[i].1.round();
                self.prise = None;
                self.verifier();
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 246, 236));
        for &(x, y, q) in &self.silhouette {
            let (bx, by) = ((x + self.decal.0) as f32 * TU, (y + self.decal.1) as f32 * TU);
            let c = (bx + TU / 2.0, by + TU / 2.0);
            let tri = match q {
                0 => [(bx, by), (bx + TU, by), c],
                1 => [(bx + TU, by), (bx + TU, by + TU), c],
                2 => [(bx + TU, by + TU), (bx, by + TU), c],
                _ => [(bx, by + TU), (bx, by), c],
            };
            t.poly(&tri, gris(120));
        }
        for i in 0..7 {
            let (x, y, r) = self.pieces[i];
            let f: Vec<(f32, f32)> = tan_forme(i, r).iter().map(|&(a, b)| ((a as f32 + x) * TU, (b as f32 + y) * TU)).collect();
            if i == 3 || i == 6 {
                // le carré et le parallélogramme : en deux triangles pour rester convexes
                t.poly(&[f[0], f[1], f[2]], TAN_COUL[i]);
                t.poly(&[f[0], f[2], f[3]], TAN_COUL[i]);
            } else {
                t.poly(&f, TAN_COUL[i]);
            }
            t.boucle(&f, 1.5, Color32::WHITE);
        }
        t.texte(150.0, 385.0, "Glisse les pièces dans la silhouette →", 14.0, gris(80));
        if self.gagne {
            bravo(t, "Silhouette remplie ! Clique pour une autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Pentominos ----------------

const PENTOS: [[(i32, i32); 5]; 12] = [
    [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    [(0, 0), (0, 1), (0, 2), (0, 3), (1, 3)],
    [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)],
    [(0, 0), (1, 0), (1, 1), (1, 2), (2, 2)],
    [(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
    [(0, 0), (1, 0), (2, 0), (1, 1), (1, 2)],
    [(0, 0), (2, 0), (0, 1), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)],
    [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)],
    [(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)],
    [(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1), (3, 1)],
];

fn pento(i: usize, r: u8) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = PENTOS[i].iter().map(|&(x, y)| if r >= 4 { (-x, y) } else { (x, y) }).collect();
    for _ in 0..r % 4 {
        v = v.into_iter().map(|(x, y)| (-y, x)).collect();
    }
    let mx = v.iter().map(|p| p.0).min().unwrap();
    let my = v.iter().map(|p| p.1).min().unwrap();
    v.into_iter().map(|(x, y)| (x - mx, y - my)).collect()
}

const PC: f32 = 22.0;
const PG: (f32, f32) = (360.0, 30.0);

pub struct Pentominos {
    forme: std::collections::HashSet<(i32, i32)>,
    pieces: Vec<(usize, f32, f32, u8)>,
    prise: Option<(usize, f32, f32, bool)>,
    niveau: usize,
    gagne: bool,
    resolus: i64,
}

impl Pentominos {
    pub fn new() -> Self {
        let mut p = Pentominos { forme: Default::default(), pieces: vec![], prise: None, niveau: 3, gagne: false, resolus: 0 };
        p.generer();
        p
    }
    fn generer(&mut self) {
        let n = self.niveau.min(10);
        'essai: loop {
            let mut forme: std::collections::HashSet<(i32, i32)> = Default::default();
            let mut ids: Vec<usize> = (0..12).collect();
            for i in (1..12).rev() {
                ids.swap(i, de(i + 1));
            }
            ids.truncate(n);
            for (k, &i) in ids.iter().enumerate() {
                let mut ok = false;
                for _ in 0..400 {
                    let f = pento(i, de(8) as u8);
                    let (px, py) = if k == 0 { (4, 4) } else { (de(11) as i32, de(11) as i32) };
                    let cases: Vec<(i32, i32)> = f.iter().map(|&(x, y)| (x + px, y + py)).collect();
                    if cases.iter().any(|c| forme.contains(c) || c.0 >= 11 || c.1 >= 15) {
                        continue;
                    }
                    if k > 0 && !cases.iter().any(|&(x, y)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| forme.contains(&(x + dx, y + dy)))) {
                        continue;
                    }
                    forme.extend(cases);
                    ok = true;
                    break;
                }
                if !ok {
                    continue 'essai;
                }
            }
            let minx = forme.iter().map(|p| p.0).min().unwrap();
            let miny = forme.iter().map(|p| p.1).min().unwrap();
            self.forme = forme.into_iter().map(|(x, y)| (x - minx, y - miny)).collect();
            if self.forme.iter().any(|p| p.0 >= 12 || p.1 >= 15) {
                continue;
            }
            self.pieces = ids.iter().enumerate().map(|(k, &i)| (i, 0.5 + (k % 3) as f32 * 5.0, 0.5 + (k / 3) as f32 * 4.6, de(4) as u8)).collect();
            self.gagne = false;
            return;
        }
    }
    fn verifier(&mut self) {
        let mut couvert = std::collections::HashSet::new();
        let mut n = 0;
        for &(i, x, y, r) in &self.pieces {
            let (gx, gy) = (((x * PC - PG.0) / PC).round() as i32, ((y * PC - PG.1) / PC).round() as i32);
            for (a, b) in pento(i, r) {
                couvert.insert((a + gx, b + gy));
                n += 1;
            }
        }
        if couvert.len() == n && couvert == self.forme {
            self.gagne = true;
            self.resolus += 1;
        }
    }
}

impl Jeu for Pentominos {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.niveau += 1;
                self.generer();
            }
            return;
        }
        let Some(s) = e.souris else { return };
        let (gx, gy) = (s.x / PC, s.y / PC);
        let sous = |p: &Vec<(usize, f32, f32, u8)>| {
            (0..p.len()).rev().find(|&k| {
                let (i, x, y, r) = p[k];
                pento(i, r).iter().any(|&(a, b)| gx >= x + a as f32 && gx < x + a as f32 + 1.0 && gy >= y + b as f32 && gy < y + b as f32 + 1.0)
            })
        };
        if e.clic_droit {
            if let Some(k) = sous(&self.pieces) {
                self.pieces[k].3 = (self.pieces[k].3 + 4) % 8;
                self.verifier();
            }
        }
        if e.clic {
            if let Some(k) = sous(&self.pieces) {
                let p = self.pieces.remove(k);
                self.pieces.push(p);
                let k = self.pieces.len() - 1;
                self.prise = Some((k, gx - p.1, gy - p.2, false));
            }
        }
        if let Some((k, dx, dy, bouge)) = &mut self.prise {
            let (nx, ny) = (gx - *dx, gy - *dy);
            if (nx - self.pieces[*k].1).abs() + (ny - self.pieces[*k].2).abs() > 0.2 {
                *bouge = true;
            }
            if *bouge {
                self.pieces[*k].1 = nx;
                self.pieces[*k].2 = ny;
            }
            if !e.tenu {
                let k = *k;
                if !*bouge {
                    let r = self.pieces[k].3;
                    self.pieces[k].3 = (r / 4) * 4 + (r + 1) % 4;
                }
                // aimanter sur la grille de la forme
                let p = &mut self.pieces[k];
                p.1 = ((p.1 * PC - PG.0) / PC).round() + PG.0 / PC;
                p.2 = ((p.2 * PC - PG.1) / PC).round() + PG.1 / PC;
                self.prise = None;
                self.verifier();
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(36, 40, 52));
        for &(x, y) in &self.forme {
            t.rect(PG.0 + x as f32 * PC, PG.1 + y as f32 * PC, PC - 1.0, PC - 1.0, gris(85));
        }
        let couleurs = [rgb(230, 80, 90), rgb(250, 170, 50), rgb(240, 220, 70), rgb(90, 200, 110), rgb(60, 180, 220), rgb(90, 110, 230), rgb(190, 100, 220), rgb(255, 130, 180), rgb(140, 220, 200), rgb(200, 160, 110), rgb(160, 200, 80), rgb(120, 140, 160)];
        for &(i, x, y, r) in &self.pieces {
            for (a, b) in pento(i, r) {
                t.rect_rond((x + a as f32) * PC + 1.0, (y + b as f32) * PC + 1.0, PC - 2.0, PC - 2.0, 3.0, couleurs[i]);
            }
        }
        t.texte(170.0, 385.0, &format!("{} pièces · remplis la forme grise", self.pieces.len()), 14.0, gris(200));
        if self.gagne {
            bravo(t, "Forme remplie ! Clique pour une forme avec une pièce de plus");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Code couleur ----------------

const CC: [Color32; 6] = [Color32::from_rgb(230, 60, 60), Color32::from_rgb(250, 200, 40), Color32::from_rgb(70, 190, 90), Color32::from_rgb(60, 120, 230), Color32::from_rgb(170, 90, 220), Color32::from_rgb(250, 140, 40)];

pub struct CodeCouleur {
    code: [u8; 4],
    essais: Vec<([u8; 4], u8, u8)>,
    courant: Vec<u8>,
    trouves: i64,
    perdu: bool,
    gagne: bool,
}

impl CodeCouleur {
    pub fn new() -> Self {
        CodeCouleur { code: [de(6) as u8, de(6) as u8, de(6) as u8, de(6) as u8], essais: vec![], courant: vec![], trouves: 0, perdu: false, gagne: false }
    }
}

impl Jeu for CodeCouleur {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if self.gagne {
            let t = self.trouves;
            *self = CodeCouleur { trouves: t, ..CodeCouleur::new() };
            return;
        }
        for k in 0..6 {
            if dist((s.x, s.y), (420.0 + (k % 3) as f32 * 50.0, 120.0 + (k / 3) as f32 * 50.0)) < 20.0 && self.courant.len() < 4 {
                self.courant.push(k as u8);
            }
        }
        if dans(s.x, s.y, 395.0, 230.0, 150.0, 36.0) {
            self.courant.pop();
        }
        if dans(s.x, s.y, 395.0, 280.0, 150.0, 40.0) && self.courant.len() == 4 {
            let g = [self.courant[0], self.courant[1], self.courant[2], self.courant[3]];
            let noirs = (0..4).filter(|&i| g[i] == self.code[i]).count() as u8;
            let communs: u8 = (0..6u8).map(|c| g.iter().filter(|x| **x == c).count().min(self.code.iter().filter(|x| **x == c).count()) as u8).sum();
            self.essais.push((g, noirs, communs - noirs));
            self.courant.clear();
            if noirs == 4 {
                self.gagne = true;
                self.trouves += 1;
            } else if self.essais.len() >= 10 {
                self.perdu = true;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 80, 50));
        t.rect_rond(40.0, 10.0, 300.0, 380.0, 10.0, rgb(160, 110, 70));
        for r in 0..10 {
            let y = 370.0 - r as f32 * 36.0;
            let ligne: Option<([u8; 4], u8, u8)> = self.essais.get(r).copied();
            for i in 0..4 {
                let x = 80.0 + i as f32 * 40.0;
                match ligne {
                    Some((g, _, _)) => t.rond(x, y, 13.0, CC[g[i] as usize]),
                    None if r == self.essais.len() => match self.courant.get(i) {
                        Some(&c) => t.rond(x, y, 13.0, CC[c as usize]),
                        None => t.cercle(x, y, 13.0, 2.0, rgb(255, 230, 150)),
                    },
                    None => t.rond(x, y, 6.0, rgb(110, 70, 40)),
                }
            }
            if let Some((_, n, b)) = ligne {
                for k in 0..4u8 {
                    let (px, py) = (260.0 + (k % 2) as f32 * 14.0, y - 6.0 + (k / 2) as f32 * 12.0);
                    let c = if k < n { Color32::BLACK } else if k < n + b { Color32::WHITE } else { rgb(110, 70, 40) };
                    t.rond(px, py, 4.5, c);
                }
            }
        }
        for k in 0..6 {
            t.rond(420.0 + (k % 3) as f32 * 50.0, 120.0 + (k / 3) as f32 * 50.0, 20.0, CC[k]);
        }
        t.rect_rond(395.0, 230.0, 150.0, 36.0, 6.0, rgb(90, 60, 40));
        t.texte(470.0, 248.0, "⌫ Retirer", 16.0, Color32::WHITE);
        t.rect_rond(395.0, 280.0, 150.0, 40.0, 6.0, if self.courant.len() == 4 { rgb(70, 160, 80) } else { rgb(90, 90, 90) });
        t.texte(470.0, 300.0, "✔ Valider", 18.0, Color32::WHITE);
        t.texte(470.0, 60.0, &format!("Codes trouvés : {}", self.trouves), 16.0, Color32::WHITE);
        if self.perdu || self.gagne {
            for i in 0..4 {
                t.rond(420.0 + i as f32 * 34.0, 350.0, 13.0, CC[self.code[i] as usize]);
            }
            t.texte(470.0, 375.0, if self.gagne { "Trouvé ! Clique pour un autre code" } else { "C'était ce code" }, 13.0, Color32::WHITE);
        }
    }
    fn score(&self) -> i64 {
        self.trouves
    }
    fn fini(&self) -> bool {
        self.perdu
    }
}

// ---------------- Dominos ----------------

pub struct Dominos {
    main: Vec<(u8, u8)>,
    ordi: Vec<(u8, u8)>,
    pioche: Vec<(u8, u8)>,
    chaine: Vec<(u8, u8)>,
    choisi: Option<usize>,
    manches: [u32; 2],
    message: String,
    attente: f32,
    tour_ordi: bool,
    passes: u32,
}

impl Dominos {
    pub fn new() -> Self {
        let mut d = Dominos { main: vec![], ordi: vec![], pioche: vec![], chaine: vec![], choisi: None, manches: [0; 2], message: String::new(), attente: 0.0, tour_ordi: false, passes: 0 };
        d.donner();
        d
    }
    fn donner(&mut self) {
        let mut tous = vec![];
        for a in 0..=6u8 {
            for b in a..=6u8 {
                tous.push((a, b));
            }
        }
        for i in (1..tous.len()).rev() {
            tous.swap(i, de(i + 1));
        }
        self.main = tous.drain(..7).collect();
        self.ordi = tous.drain(..7).collect();
        self.pioche = tous;
        self.chaine.clear();
        self.choisi = None;
        self.tour_ordi = false;
        self.passes = 0;
        self.message = "À toi de commencer : pose n'importe quel domino".into();
    }
    fn bouts(&self) -> Option<(u8, u8)> {
        Some((self.chaine.first()?.0, self.chaine.last()?.1))
    }
    fn jouable(&self, d: (u8, u8)) -> bool {
        match self.bouts() {
            None => true,
            Some((g, dr)) => d.0 == g || d.1 == g || d.0 == dr || d.1 == dr,
        }
    }
    /// Pose à gauche (`gauche`) ou à droite, en retournant le domino si besoin.
    fn poser(&mut self, d: (u8, u8), gauche: bool) -> bool {
        match self.bouts() {
            None => {
                self.chaine.push(d);
                true
            }
            Some((g, dr)) => {
                if gauche {
                    if d.1 == g {
                        self.chaine.insert(0, d);
                    } else if d.0 == g {
                        self.chaine.insert(0, (d.1, d.0));
                    } else {
                        return false;
                    }
                } else if d.0 == dr {
                    self.chaine.push(d);
                } else if d.1 == dr {
                    self.chaine.push((d.1, d.0));
                } else {
                    return false;
                }
                true
            }
        }
    }
    fn fin_manche(&mut self) {
        let pts = |v: &Vec<(u8, u8)>| v.iter().map(|d| (d.0 + d.1) as u32).sum::<u32>();
        let gagnant = if self.main.is_empty() { 0 } else if self.ordi.is_empty() { 1 } else if pts(&self.main) <= pts(&self.ordi) { 0 } else { 1 };
        self.manches[gagnant] += 1;
        self.message = if gagnant == 0 { "Tu gagnes la manche !".into() } else { "L'ordi gagne la manche.".into() };
        self.attente = 2.5;
    }
    fn geo_main(k: usize) -> (f32, f32) {
        (20.0 + k as f32 * 44.0, 330.0)
    }
}

fn dessine_domino(t: &Toile, x: f32, y: f32, d: (u8, u8), vertical: bool, s: f32, fond: Color32) {
    let (w, h) = if vertical { (s, s * 2.0) } else { (s * 2.0, s) };
    t.rect_rond(x, y, w, h, 3.0, fond);
    t.cadre(x, y, w, h, 1.0, gris(60));
    let points = |v: u8, cx: f32, cy: f32| {
        let o = s * 0.27;
        let pos: &[(f32, f32)] = match v {
            1 => &[(0.0, 0.0)],
            2 => &[(-1.0, -1.0), (1.0, 1.0)],
            3 => &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
            4 => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
            5 => &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
            6 => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
            _ => &[],
        };
        for (a, b) in pos {
            t.rond(cx + a * o, cy + b * o, s * 0.08, gris(20));
        }
    };
    if vertical {
        t.trait_(x + 2.0, y + s, x + s - 2.0, y + s, 1.0, gris(90));
        points(d.0, x + s / 2.0, y + s / 2.0);
        points(d.1, x + s / 2.0, y + s * 1.5);
    } else {
        t.trait_(x + s, y + 2.0, x + s, y + s - 2.0, 1.0, gris(90));
        points(d.0, x + s / 2.0, y + s / 2.0);
        points(d.1, x + s * 1.5, y + s / 2.0);
    }
}

impl Jeu for Dominos {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.attente > 0.0 {
            self.attente -= dt;
            if self.attente <= 0.0 && self.manches.iter().all(|m| *m < 3) {
                self.donner();
            }
            return;
        }
        if self.tour_ordi {
            self.attente = 0.0;
            let coup = self.ordi.iter().enumerate().filter(|(_, d)| self.jouable(**d)).max_by_key(|(_, d)| d.0 + d.1).map(|(i, _)| i);
            match coup {
                Some(i) => {
                    let d = self.ordi.remove(i);
                    if !self.poser(d, false) {
                        self.poser(d, true);
                    }
                    self.passes = 0;
                    self.message = format!("L'ordi pose {}|{}", d.0, d.1);
                }
                None => {
                    if let Some(d) = self.pioche.pop() {
                        self.ordi.push(d);
                        self.message = "L'ordi pioche".into();
                        return;
                    }
                    self.passes += 1;
                    self.message = "L'ordi passe".into();
                }
            }
            self.tour_ordi = false;
            if self.ordi.is_empty() || self.passes >= 2 {
                self.fin_manche();
            }
            return;
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        for k in 0..self.main.len() {
            let (x, y) = Self::geo_main(k);
            if dans(s.x, s.y, x, y, 36.0, 60.0) {
                self.choisi = Some(k);
                if self.chaine.is_empty() {
                    let d = self.main.remove(k);
                    self.poser(d, false);
                    self.choisi = None;
                    self.tour_ordi = true;
                }
                return;
            }
        }
        // pioche ou passe
        if dans(s.x, s.y, 520.0, 330.0, 100.0, 50.0) && !self.main.iter().any(|d| self.jouable(*d)) {
            if let Some(d) = self.pioche.pop() {
                self.main.push(d);
            } else {
                self.passes += 1;
                self.tour_ordi = true;
                if self.passes >= 2 {
                    self.fin_manche();
                }
            }
            return;
        }
        if let Some(k) = self.choisi {
            let gauche = s.x < L / 2.0;
            let d = self.main[k];
            if self.poser(d, gauche) || self.poser(d, !gauche) {
                self.main.remove(k);
                self.choisi = None;
                self.passes = 0;
                if self.main.is_empty() {
                    self.fin_manche();
                } else {
                    self.tour_ordi = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 100, 60));
        // chaîne en serpentin
        let s = 16.0;
        let par_ligne = 15;
        for (k, d) in self.chaine.iter().enumerate() {
            let ligne = k / par_ligne;
            let col = k % par_ligne;
            let col = if ligne % 2 == 0 { col } else { par_ligne - 1 - col };
            let (x, y) = (20.0 + col as f32 * 40.0, 60.0 + ligne as f32 * 34.0);
            let d = if ligne % 2 == 0 { *d } else { (d.1, d.0) };
            dessine_domino(t, x, y, d, false, s, Color32::WHITE);
        }
        if let Some((g, d)) = self.bouts() {
            t.texte(80.0, 30.0, &format!("◀ bout gauche : {g}"), 14.0, Color32::WHITE);
            t.texte(560.0, 30.0, &format!("bout droit : {d} ▶"), 14.0, Color32::WHITE);
        }
        for (k, d) in self.main.iter().enumerate() {
            let (x, y) = Self::geo_main(k);
            let fond = if self.choisi == Some(k) { rgb(255, 240, 150) } else if self.jouable(*d) { Color32::WHITE } else { gris(190) };
            dessine_domino(t, x, y, *d, true, 30.0, fond);
        }
        let bloque = !self.main.iter().any(|d| self.jouable(*d));
        t.rect_rond(520.0, 330.0, 100.0, 50.0, 6.0, if bloque { rgb(200, 140, 40) } else { gris(90) });
        t.texte(570.0, 355.0, if self.pioche.is_empty() { "Passer" } else { "Piocher" }, 16.0, Color32::WHITE);
        t.texte(320.0, 300.0, &format!("{} · ordi : {} dominos · pioche : {} · manches {} - {}", self.message, self.ordi.len(), self.pioche.len(), self.manches[0], self.manches[1]), 13.0, Color32::WHITE);
        if self.choisi.is_some() {
            t.texte(320.0, 12.0, "Clique à gauche ou à droite de la table pour poser", 13.0, rgb(255, 240, 150));
        }
    }
    fn score(&self) -> i64 {
        self.manches[0] as i64
    }
    fn fini(&self) -> bool {
        self.manches.iter().any(|m| *m >= 3) && self.attente <= 0.0
    }
}

// ---------------- 4 en ligne en 3D ----------------

pub struct Puissance3D {
    g: [i8; 64],
    gagnant: Option<i8>,
    victoires: i64,
    attente: f32,
    lignes: Vec<[usize; 4]>,
}

fn idx3(x: usize, y: usize, z: usize) -> usize {
    z * 16 + y * 4 + x
}

impl Puissance3D {
    pub fn new() -> Self {
        let mut lignes = vec![];
        let mut dirs = vec![];
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                for dz in -1i32..=1 {
                    if (dx, dy, dz) > (0, 0, 0) {
                        dirs.push((dx, dy, dz));
                    }
                }
            }
        }
        for z in 0..4i32 {
            for y in 0..4i32 {
                for x in 0..4i32 {
                    for &(dx, dy, dz) in &dirs {
                        let fin = (x + 3 * dx, y + 3 * dy, z + 3 * dz);
                        if (0..4).contains(&fin.0) && (0..4).contains(&fin.1) && (0..4).contains(&fin.2) {
                            let mut l = [0; 4];
                            for (i, c) in l.iter_mut().enumerate() {
                                *c = idx3((x + i as i32 * dx) as usize, (y + i as i32 * dy) as usize, (z + i as i32 * dz) as usize);
                            }
                            lignes.push(l);
                        }
                    }
                }
            }
        }
        Puissance3D { g: [0; 64], gagnant: None, victoires: 0, attente: 0.0, lignes }
    }
    fn hauteur(&self, x: usize, y: usize) -> Option<usize> {
        (0..4).find(|&z| self.g[idx3(x, y, z)] == 0)
    }
    fn gagne(&self, j: i8) -> bool {
        self.lignes.iter().any(|l| l.iter().all(|&c| self.g[c] == j))
    }
    fn coup_ordi(&self) -> Option<(usize, usize)> {
        let coups: Vec<(usize, usize)> = (0..16).map(|k| (k % 4, k / 4)).filter(|&(x, y)| self.hauteur(x, y).is_some()).collect();
        for j in [-1i8, 1] {
            for &(x, y) in &coups {
                let mut g = self.g;
                g[idx3(x, y, self.hauteur(x, y).unwrap())] = j;
                if self.lignes.iter().any(|l| l.iter().all(|&c| g[c] == j)) {
                    return Some((x, y));
                }
            }
        }
        // évite de donner un coup gagnant juste au-dessus, préfère les lignes ouvertes
        let mut mieux = None;
        let mut meilleur = i32::MIN;
        for &(x, y) in &coups {
            let z = self.hauteur(x, y).unwrap();
            let mut g = self.g;
            g[idx3(x, y, z)] = -1;
            let mut note = 0;
            if z < 3 {
                let mut g2 = g;
                g2[idx3(x, y, z + 1)] = 1;
                if self.lignes.iter().any(|l| l.iter().all(|&c| g2[c] == 1)) {
                    note -= 1000;
                }
            }
            for l in &self.lignes {
                if l.contains(&idx3(x, y, z)) {
                    let a = l.iter().filter(|&&c| g[c] == -1).count() as i32;
                    let b = l.iter().filter(|&&c| g[c] == 1).count() as i32;
                    if b == 0 {
                        note += a * a;
                    }
                    if a == 1 {
                        note += b * b;
                    }
                }
            }
            note += de(3) as i32;
            if note > meilleur {
                meilleur = note;
                mieux = Some((x, y));
            }
        }
        mieux
    }
    fn plein(&self) -> bool {
        self.g.iter().all(|c| *c != 0)
    }
}

impl Jeu for Puissance3D {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.gagnant.is_some() || self.plein() {
            self.attente -= dt;
            if e.clic && self.attente <= 0.0 {
                let v = self.victoires;
                *self = Puissance3D { victoires: v, ..Puissance3D::new() };
            }
            return;
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        for z in 0..4 {
            let (ox, oy) = (20.0 + z as f32 * 155.0, 100.0);
            let (x, y) = ((s.x - ox) / 34.0, (s.y - oy) / 34.0);
            if x >= 0.0 && y >= 0.0 && x < 4.0 && y < 4.0 {
                let (x, y) = (x as usize, y as usize);
                if let Some(h) = self.hauteur(x, y) {
                    self.g[idx3(x, y, h)] = 1;
                    if self.gagne(1) {
                        self.gagnant = Some(1);
                        self.victoires += 1;
                        self.attente = 0.5;
                        return;
                    }
                    if let Some((ox2, oy2)) = self.coup_ordi() {
                        let h2 = self.hauteur(ox2, oy2).unwrap();
                        self.g[idx3(ox2, oy2, h2)] = -1;
                        if self.gagne(-1) {
                            self.gagnant = Some(-1);
                            self.attente = 0.5;
                        }
                    }
                }
                return;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(26, 30, 48));
        let gagnante: Option<&[usize; 4]> = self.gagnant.and_then(|j| self.lignes.iter().find(|l| l.iter().all(|&c| self.g[c] == j)));
        for z in 0..4 {
            let (ox, oy) = (20.0 + z as f32 * 155.0, 100.0);
            t.texte(ox + 68.0, oy - 20.0, &format!("Étage {}", z + 1), 15.0, gris(200));
            t.rect_rond(ox - 4.0, oy - 4.0, 144.0, 144.0, 8.0, rgb(50, 60, 100));
            for y in 0..4 {
                for x in 0..4 {
                    let k = idx3(x, y, z);
                    let (cx, cy) = (ox + x as f32 * 34.0 + 17.0, oy + y as f32 * 34.0 + 17.0);
                    let c = match self.g[k] {
                        1 => rgb(255, 210, 60),
                        -1 => rgb(230, 60, 80),
                        _ => rgb(30, 36, 60),
                    };
                    t.rond(cx, cy, 13.0, c);
                    if gagnante.is_some_and(|l| l.contains(&k)) {
                        t.cercle(cx, cy, 15.0, 3.0, Color32::WHITE);
                    }
                }
            }
        }
        t.texte(L / 2.0, 30.0, "Toi : jaune · ordi : rouge. Clique une case, le pion descend à l'étage libre le plus bas.", 14.0, Color32::WHITE);
        if let Some(j) = self.gagnant {
            bravo(t, if j == 1 { "Gagné ! Clique pour rejouer" } else { "L'ordi a aligné 4 pions. Clique pour rejouer" });
        } else if self.plein() {
            bravo(t, "Match nul. Clique pour rejouer");
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Morpion ultime ----------------

pub struct MorpionUltime {
    g: [[i8; 9]; 9],
    grands: [i8; 9],
    impose: Option<usize>,
    gagnant: Option<i8>,
    victoires: i64,
    dernier: Option<(usize, usize)>,
}

const LIGNES3: [[usize; 3]; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];

fn gagnant3x3(g: &[i8; 9]) -> i8 {
    for l in LIGNES3 {
        if g[l[0]] != 0 && g[l[0]] != 2 && g[l[0]] == g[l[1]] && g[l[1]] == g[l[2]] {
            return g[l[0]];
        }
    }
    if g.iter().all(|c| *c != 0) { 2 } else { 0 }
}

impl MorpionUltime {
    pub fn new() -> Self {
        MorpionUltime { g: [[0; 9]; 9], grands: [0; 9], impose: None, gagnant: None, victoires: 0, dernier: None }
    }
    fn permis(&self) -> Vec<(usize, usize)> {
        let grilles: Vec<usize> = match self.impose {
            Some(b) if self.grands[b] == 0 => vec![b],
            _ => (0..9).filter(|&b| self.grands[b] == 0).collect(),
        };
        grilles.iter().flat_map(|&b| (0..9).filter(move |&c| self.g[b][c] == 0).map(move |c| (b, c))).collect()
    }
    fn jouer(&mut self, b: usize, c: usize, j: i8) {
        self.g[b][c] = j;
        self.grands[b] = gagnant3x3(&self.g[b]);
        self.impose = Some(c);
        self.dernier = Some((b, c));
        let w = gagnant3x3(&self.grands.map(|v| if v == 2 { 0 } else { v }));
        if w == 1 || w == -1 {
            self.gagnant = Some(w);
            if w == 1 {
                self.victoires += 1;
            }
        } else if self.permis().is_empty() {
            self.gagnant = Some(0);
        }
    }
    fn coup_ordi(&self) -> Option<(usize, usize)> {
        let coups = self.permis();
        let mut mieux = None;
        let mut meilleur = i32::MIN;
        for &(b, c) in &coups {
            let mut note = de(4) as i32;
            let mut g = self.g[b];
            g[c] = -1;
            if gagnant3x3(&g) == -1 {
                note += 50;
                let mut gr = self.grands;
                gr[b] = -1;
                if gagnant3x3(&gr) == -1 {
                    note += 1000;
                }
            }
            let mut g2 = self.g[b];
            g2[c] = 1;
            if gagnant3x3(&g2) == 1 {
                note += 40;
            }
            // n'envoie pas l'adversaire dans une grille libre où il gagnerait tout de suite
            if self.grands[c] == 0 {
                let menace = (0..9).any(|k| {
                    let mut g3 = self.g[c];
                    if g3[k] != 0 {
                        return false;
                    }
                    g3[k] = 1;
                    gagnant3x3(&g3) == 1
                });
                if menace {
                    note -= 30;
                }
            } else {
                note -= 15;
            }
            if c == 4 {
                note += 3;
            }
            if note > meilleur {
                meilleur = note;
                mieux = Some((b, c));
            }
        }
        mieux
    }
}

impl Jeu for MorpionUltime {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagnant.is_some() {
            let v = self.victoires;
            *self = MorpionUltime { victoires: v, ..MorpionUltime::new() };
            return;
        }
        let Some(s) = e.souris else { return };
        let (ox, oy, c) = (170.0, 20.0, 40.0);
        let (gx, gy) = ((s.x - ox) / c, (s.y - oy) / c);
        if gx < 0.0 || gy < 0.0 || gx >= 9.0 || gy >= 9.0 {
            return;
        }
        let (gx, gy) = (gx as usize, gy as usize);
        let b = (gy / 3) * 3 + gx / 3;
        let k = (gy % 3) * 3 + gx % 3;
        if self.permis().contains(&(b, k)) {
            self.jouer(b, k, 1);
            if self.gagnant.is_none() {
                if let Some((b2, k2)) = self.coup_ordi() {
                    self.jouer(b2, k2, -1);
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 245, 250));
        let (ox, oy, c) = (170.0, 20.0, 40.0);
        let permis = self.permis();
        for b in 0..9 {
            let (bx, by) = (ox + (b % 3) as f32 * 3.0 * c, oy + (b / 3) as f32 * 3.0 * c);
            let actif = permis.iter().any(|p| p.0 == b) && self.gagnant.is_none();
            t.rect(bx + 2.0, by + 2.0, 3.0 * c - 4.0, 3.0 * c - 4.0, if actif { rgb(255, 248, 200) } else { Color32::WHITE });
            for k in 0..9 {
                let (x, y) = (bx + (k % 3) as f32 * c, by + (k / 3) as f32 * c);
                t.cadre(x + 4.0, y + 4.0, c - 8.0, c - 8.0, 0.5, gris(210));
                let dernier = self.dernier == Some((b, k));
                match self.g[b][k] {
                    1 => {
                        let col = if dernier { rgb(20, 60, 200) } else { rgb(60, 110, 230) };
                        t.trait_(x + 10.0, y + 10.0, x + c - 10.0, y + c - 10.0, 3.0, col);
                        t.trait_(x + c - 10.0, y + 10.0, x + 10.0, y + c - 10.0, 3.0, col);
                    }
                    -1 => t.cercle(x + c / 2.0, y + c / 2.0, c * 0.3, 3.0, if dernier { rgb(180, 20, 40) } else { rgb(230, 70, 90) }),
                    _ => {}
                }
            }
            match self.grands[b] {
                1 => {
                    t.rect(bx + 2.0, by + 2.0, 3.0 * c - 4.0, 3.0 * c - 4.0, Color32::from_rgba_unmultiplied(60, 110, 230, 60));
                    t.trait_(bx + 15.0, by + 15.0, bx + 3.0 * c - 15.0, by + 3.0 * c - 15.0, 8.0, rgb(60, 110, 230));
                    t.trait_(bx + 3.0 * c - 15.0, by + 15.0, bx + 15.0, by + 3.0 * c - 15.0, 8.0, rgb(60, 110, 230));
                }
                -1 => {
                    t.rect(bx + 2.0, by + 2.0, 3.0 * c - 4.0, 3.0 * c - 4.0, Color32::from_rgba_unmultiplied(230, 70, 90, 60));
                    t.cercle(bx + 1.5 * c, by + 1.5 * c, c * 1.1, 8.0, rgb(230, 70, 90));
                }
                2 => t.rect(bx + 2.0, by + 2.0, 3.0 * c - 4.0, 3.0 * c - 4.0, Color32::from_black_alpha(40)),
                _ => {}
            }
        }
        for k in 1..3 {
            let p = k as f32 * 3.0 * c;
            t.trait_(ox + p, oy, ox + p, oy + 9.0 * c, 4.0, gris(40));
            t.trait_(ox, oy + p, ox + 9.0 * c, oy + p, 4.0, gris(40));
        }
        t.texte_g(10.0, 40.0, "Toi : ✕", 16.0, rgb(60, 110, 230));
        t.texte_g(10.0, 64.0, "Ordi : ◯", 16.0, rgb(230, 70, 90));
        t.texte_g(10.0, 100.0, "Joue dans la", 13.0, gris(80));
        t.texte_g(10.0, 118.0, "zone jaune", 13.0, gris(80));
        if let Some(g) = self.gagnant {
            bravo(t, match g {
                1 => "Tu gagnes le grand morpion ! Clique pour rejouer",
                -1 => "L'ordi gagne. Clique pour rejouer",
                _ => "Match nul. Clique pour rejouer",
            });
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}
