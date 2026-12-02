//! Salle des casse-têtes, jeux 2 : awalé, hex, quarto, tours de Hanoï, 2048 en variantes, lumières à éteindre,
//! mots en chaîne, traversées de rivière, cryptogrammes, devine qui, énigme d'Einstein, tubes de couleurs.
use crate::arcade::*;
use crate::casse1::{bravo, cadre, case_sous};
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🌰 Awalé", aide: "Clique un de tes trous (en bas) pour semer ses graines. Tu prends les graines quand ta dernière tombe chez l'ordi sur 2 ou 3.", creer: || Box::new(Awale::new()) },
        Def { nom: "⬡ Hex", aide: "Relie le haut et le bas avec tes pions rouges. L'ordi (bleu) veut relier la gauche et la droite. Pas de match nul possible !", creer: || Box::new(Hex::new()) },
        Def { nom: "♜ Quarto", aide: "Pose la pièce qu'on te donne, puis choisis celle que l'ordi devra poser. 4 pièces alignées avec un point commun = gagné.", creer: || Box::new(Quarto::new()) },
        Def { nom: "🗼 Tours de Hanoï", aide: "Déplace toute la tour sur la tige de droite. Clique une tige pour prendre, une autre pour poser. Jamais un grand disque sur un petit.", creer: || Box::new(Hanoi::new()) },
        Def { nom: "🔢 2048 en variantes", aide: "Flèches, ZQSD ou glisser à la souris. Choisis 4×4, 5×5 ou hexagone en haut. Sur l'hexagone : pavé 7 9 4 6 1 3.", creer: || Box::new(Fusion::new()) },
        Def { nom: "💡 Lumières à éteindre", aide: "Clique une lampe : elle et ses voisines changent. Éteins tout.", creer: || Box::new(Lumieres::new()) },
        Def { nom: "🔗 Mots en chaîne", aide: "Tape un mot qui commence par la dernière lettre du mot précédent, puis Entrée. 20 secondes par mot, contre l'ordi.", creer: || Box::new(MotsChaine::new()) },
        Def { nom: "🚣 Traversées de rivière", aide: "Clique les personnages pour les mettre dans la barque, puis « Traverser ». 3 énigmes célèbres.", creer: || Box::new(Traversee::new()) },
        Def { nom: "🔐 Cryptogrammes", aide: "Chaque lettre a été remplacée par une autre. Clique une lettre codée puis tape la vraie lettre.", creer: || Box::new(Cryptogramme::new()) },
        Def { nom: "🕵 Devine qui", aide: "Pose des questions avec les boutons, clique les visages pour les retourner, puis « Je devine » et clique le bon.", creer: || Box::new(DevineQui::new()) },
        Def { nom: "🐟 Énigme d'Einstein", aide: "Lis les indices et remplis le tableau (clique une case pour changer). Qui a le poisson ?", creer: || Box::new(Einstein::new()) },
        Def { nom: "🧪 Tubes de couleurs", aide: "Clique un tube puis un autre pour verser. On ne verse que sur la même couleur ou dans un tube vide. Un tube = une couleur.", creer: || Box::new(Tubes::new()) },
    ]
}

// ---------------- Awalé ----------------

pub struct Awale {
    t: [u8; 12],
    greniers: [u32; 2],
    message: String,
    fin: bool,
    victoires: i64,
    dernier: Option<usize>,
}

fn semer(t: &mut [u8; 12], greniers: &mut [u32; 2], k: usize, joueur: usize) -> Option<usize> {
    let mut n = t[k];
    if n == 0 {
        return None;
    }
    t[k] = 0;
    let mut i = k;
    while n > 0 {
        i = (i + 1) % 12;
        if i == k {
            continue;
        }
        t[i] += 1;
        n -= 1;
    }
    // prises chez l'adversaire
    let chez_lui = |i: usize| if joueur == 0 { i >= 6 } else { i < 6 };
    let sauvegarde = *t;
    let mut pris = 0;
    let mut j = i;
    while chez_lui(j) && (t[j] == 2 || t[j] == 3) {
        pris += t[j] as u32;
        t[j] = 0;
        j = (j + 11) % 12;
    }
    // si la prise affame l'adversaire, elle ne compte pas
    let reste: u32 = (0..12).filter(|&x| chez_lui(x)).map(|x| t[x] as u32).sum();
    if reste == 0 && pris > 0 {
        *t = sauvegarde;
        pris = 0;
    }
    greniers[joueur] += pris;
    Some(i)
}

fn coups_awale(t: &[u8; 12], joueur: usize) -> Vec<usize> {
    let mien: Vec<usize> = if joueur == 0 { (0..6).collect() } else { (6..12).collect() };
    let adverse_vide = (0..12).filter(|&x| if joueur == 0 { x >= 6 } else { x < 6 }).all(|x| t[x] == 0);
    mien.into_iter().filter(|&k| t[k] > 0).filter(|&k| {
        if !adverse_vide {
            return true;
        }
        // il faut nourrir l'adversaire
        let mut t2 = *t;
        let mut g = [0; 2];
        semer(&mut t2, &mut g, k, joueur);
        (0..12).filter(|&x| if joueur == 0 { x >= 6 } else { x < 6 }).any(|x| t2[x] > 0)
    }).collect()
}

fn note_awale(t: &[u8; 12], g: [u32; 2], joueur: usize, prof: u32) -> i32 {
    let coups = coups_awale(t, joueur);
    if prof == 0 || coups.is_empty() {
        return g[1] as i32 - g[0] as i32;
    }
    let mut mieux = if joueur == 1 { i32::MIN } else { i32::MAX };
    for k in coups {
        let mut t2 = *t;
        let mut g2 = g;
        semer(&mut t2, &mut g2, k, joueur);
        let n = note_awale(&t2, g2, 1 - joueur, prof - 1);
        mieux = if joueur == 1 { mieux.max(n) } else { mieux.min(n) };
    }
    mieux
}

impl Awale {
    pub fn new() -> Self {
        Awale { t: [4; 12], greniers: [0; 2], message: "À toi : clique un trou en bas".into(), fin: false, victoires: 0, dernier: None }
    }
    fn pos(k: usize) -> (f32, f32) {
        if k < 6 {
            (110.0 + k as f32 * 84.0, 260.0)
        } else {
            (110.0 + (11 - k) as f32 * 84.0, 150.0)
        }
    }
    fn verifier_fin(&mut self, prochain: usize) {
        if self.greniers[0] > 24 || self.greniers[1] > 24 || coups_awale(&self.t, prochain).is_empty() {
            for k in 0..12 {
                self.greniers[if k < 6 { 0 } else { 1 }] += self.t[k] as u32;
                self.t[k] = 0;
            }
            self.fin = true;
            if self.greniers[0] > self.greniers[1] {
                self.victoires += 1;
                self.message = "Tu gagnes ! Clique pour rejouer".into();
            } else if self.greniers[0] < self.greniers[1] {
                self.message = "L'ordi gagne. Clique pour rejouer".into();
            } else {
                self.message = "Égalité ! Clique pour rejouer".into();
            }
        }
    }
}

impl Jeu for Awale {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.fin {
            let v = self.victoires;
            *self = Awale { victoires: v, ..Awale::new() };
            return;
        }
        let Some(s) = e.souris else { return };
        let Some(k) = (0..6).find(|&k| dist((s.x, s.y), Self::pos(k)) < 36.0) else { return };
        if !coups_awale(&self.t, 0).contains(&k) {
            self.message = if self.t[k] == 0 { "Ce trou est vide".into() } else { "Tu dois donner des graines à l'ordi".into() };
            return;
        }
        semer(&mut self.t, &mut self.greniers, k, 0);
        self.verifier_fin(1);
        if self.fin {
            return;
        }
        let coups = coups_awale(&self.t, 1);
        let mut mieux = (i32::MIN, coups[0]);
        for &c in &coups {
            let mut t2 = self.t;
            let mut g2 = self.greniers;
            semer(&mut t2, &mut g2, c, 1);
            let n = note_awale(&t2, g2, 0, 4) * 10 + de(5) as i32;
            if n > mieux.0 {
                mieux = (n, c);
            }
        }
        semer(&mut self.t, &mut self.greniers, mieux.1, 1);
        self.dernier = Some(mieux.1);
        self.message = "À toi".into();
        self.verifier_fin(0);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(70, 45, 30));
        t.rect_rond(50.0, 95.0, 540.0, 220.0, 60.0, rgb(150, 100, 55));
        for k in 0..12 {
            let (x, y) = Self::pos(k);
            t.rond(x, y, 36.0, rgb(100, 65, 35));
            if self.dernier == Some(k) {
                t.cercle(x, y, 38.0, 2.0, rgb(255, 220, 120));
            }
            for g in 0..self.t[k].min(20) {
                let a = g as f32 * 2.4;
                let r = 6.0 + (g as f32).sqrt() * 5.0;
                t.rond(x + a.cos() * r.min(26.0), y + a.sin() * r.min(26.0), 5.0, rgb(230, 210, 170));
            }
            t.texte(x, if k < 6 { y + 50.0 } else { y - 50.0 }, &self.t[k].to_string(), 16.0, Color32::WHITE);
        }
        t.texte(320.0, 25.0, &format!("Ordi : {} graines", self.greniers[1]), 18.0, rgb(255, 180, 150));
        t.texte(320.0, 345.0, &format!("Toi : {} graines", self.greniers[0]), 18.0, rgb(180, 230, 255));
        t.texte(320.0, 380.0, &self.message, 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Hex ----------------

const HX: usize = 9;

pub struct Hex {
    g: [i8; HX * HX],
    gagnant: Option<i8>,
    victoires: i64,
}

fn hex_relie(g: &[i8; HX * HX], j: i8) -> bool {
    // j = 1 relie haut-bas, j = -1 relie gauche-droite
    let mut vu = [false; HX * HX];
    let mut pile: Vec<usize> = (0..HX).map(|i| if j == 1 { i } else { i * HX }).filter(|&k| g[k] == j).collect();
    for &k in &pile {
        vu[k] = true;
    }
    while let Some(k) = pile.pop() {
        let (r, c) = ((k / HX) as i32, (k % HX) as i32);
        if (j == 1 && r as usize == HX - 1) || (j == -1 && c as usize == HX - 1) {
            return true;
        }
        for (dr, dc) in [(-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0)] {
            let (nr, nc) = (r + dr, c + dc);
            if nr >= 0 && nc >= 0 && (nr as usize) < HX && (nc as usize) < HX {
                let n = nr as usize * HX + nc as usize;
                if !vu[n] && g[n] == j {
                    vu[n] = true;
                    pile.push(n);
                }
            }
        }
    }
    false
}

impl Hex {
    pub fn new() -> Self {
        Hex { g: [0; HX * HX], gagnant: None, victoires: 0 }
    }
    fn centre(k: usize) -> (f32, f32) {
        let (r, c) = ((k / HX) as f32, (k % HX) as f32);
        (120.0 + c * 32.0 + r * 16.0, 45.0 + r * 28.0)
    }
    fn coup_ordi(&self) -> usize {
        let libres: Vec<usize> = (0..HX * HX).filter(|&k| self.g[k] == 0).collect();
        let mut mieux = (-1i32, libres[0]);
        for &k in &libres {
            let mut gagne = 0;
            for _ in 0..40 {
                let mut g = self.g;
                g[k] = -1;
                let mut reste: Vec<usize> = libres.iter().copied().filter(|&x| x != k).collect();
                for i in (1..reste.len()).rev() {
                    reste.swap(i, de(i + 1));
                }
                // remplissage au hasard, moitié chacun (l'humain joue ensuite)
                for (i, x) in reste.iter().enumerate() {
                    g[*x] = if i % 2 == 0 { 1 } else { -1 };
                }
                if hex_relie(&g, -1) {
                    gagne += 1;
                }
            }
            if gagne > mieux.0 {
                mieux = (gagne, k);
            }
        }
        mieux.1
    }
}

impl Jeu for Hex {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagnant.is_some() {
            let v = self.victoires;
            *self = Hex { victoires: v, ..Hex::new() };
            return;
        }
        let Some(s) = e.souris else { return };
        let Some(k) = (0..HX * HX).find(|&k| dist((s.x, s.y), Self::centre(k)) < 15.0) else { return };
        if self.g[k] != 0 {
            return;
        }
        self.g[k] = 1;
        if hex_relie(&self.g, 1) {
            self.gagnant = Some(1);
            self.victoires += 1;
            return;
        }
        let c = self.coup_ordi();
        self.g[c] = -1;
        if hex_relie(&self.g, -1) {
            self.gagnant = Some(-1);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(240, 236, 226));
        // bords colorés
        let (a, b) = (Self::centre(0), Self::centre(HX - 1));
        t.trait_(a.0 - 16.0, a.1 - 18.0, b.0 + 16.0, b.1 - 18.0, 6.0, rgb(220, 60, 60));
        let (a, b) = (Self::centre(HX * (HX - 1)), Self::centre(HX * HX - 1));
        t.trait_(a.0 - 16.0, a.1 + 18.0, b.0 + 16.0, b.1 + 18.0, 6.0, rgb(220, 60, 60));
        let (a, b) = (Self::centre(0), Self::centre(HX * (HX - 1)));
        t.trait_(a.0 - 20.0, a.1, b.0 - 20.0, b.1, 6.0, rgb(50, 110, 230));
        let (a, b) = (Self::centre(HX - 1), Self::centre(HX * HX - 1));
        t.trait_(a.0 + 20.0, a.1, b.0 + 20.0, b.1, 6.0, rgb(50, 110, 230));
        for k in 0..HX * HX {
            let (x, y) = Self::centre(k);
            let pts: Vec<(f32, f32)> = (0..6).map(|i| {
                let a = std::f32::consts::PI / 3.0 * i as f32 + std::f32::consts::PI / 6.0;
                (x + a.cos() * 17.5, y + a.sin() * 17.5)
            }).collect();
            let c = match self.g[k] {
                1 => rgb(220, 60, 60),
                -1 => rgb(50, 110, 230),
                _ => rgb(250, 248, 240),
            };
            t.poly(&pts, c);
            t.boucle(&pts, 1.0, gris(120));
        }
        t.texte_g(470.0, 60.0, "Toi : haut ↔ bas", 14.0, rgb(220, 60, 60));
        t.texte_g(470.0, 82.0, "Ordi : gauche ↔ droite", 14.0, rgb(50, 110, 230));
        if let Some(g) = self.gagnant {
            bravo(t, if g == 1 { "Tu as relié le haut et le bas ! Clique pour rejouer" } else { "L'ordi a relié ses bords. Clique pour rejouer" });
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Quarto ----------------

pub struct Quarto {
    plateau: [Option<u8>; 16],
    reste: Vec<u8>,
    a_poser: Option<u8>,
    gagnant: Option<i8>,
    victoires: i64,
    message: String,
}

fn quarto_ligne(p: &[Option<u8>; 16]) -> Option<[usize; 4]> {
    let mut lignes: Vec<[usize; 4]> = vec![];
    for i in 0..4 {
        lignes.push([i * 4, i * 4 + 1, i * 4 + 2, i * 4 + 3]);
        lignes.push([i, i + 4, i + 8, i + 12]);
    }
    lignes.push([0, 5, 10, 15]);
    lignes.push([3, 6, 9, 12]);
    lignes.into_iter().find(|l| {
        let v: Vec<u8> = l.iter().filter_map(|&k| p[k]).collect();
        v.len() == 4 && (v.iter().fold(15, |a, b| a & b) != 0 || v.iter().fold(0, |a, b| a | b) != 15)
    })
}

impl Quarto {
    pub fn new() -> Self {
        let mut q = Quarto { plateau: [None; 16], reste: (0..16).collect(), a_poser: None, gagnant: None, victoires: 0, message: String::new() };
        let p = q.reste.remove(de(16));
        q.a_poser = Some(p);
        q.message = "Pose la pièce que l'ordi t'a donnée".into();
        q
    }
    fn case(k: usize) -> (f32, f32) {
        (130.0 + (k % 4) as f32 * 70.0, 70.0 + (k / 4) as f32 * 70.0)
    }
    fn reserve(i: usize) -> (f32, f32) {
        (440.0 + (i % 4) as f32 * 46.0, 60.0 + (i / 4) as f32 * 60.0)
    }
    fn gagnant_avec(&self, p: u8) -> Option<usize> {
        (0..16).filter(|&k| self.plateau[k].is_none()).find(|&k| {
            let mut b = self.plateau;
            b[k] = Some(p);
            quarto_ligne(&b).is_some()
        })
    }
}

fn dessine_piece(t: &Toile, x: f32, y: f32, p: u8, echelle: f32) {
    let grand = p & 1 != 0;
    let fonce = p & 2 != 0;
    let rond = p & 4 != 0;
    let creux = p & 8 != 0;
    let r = if grand { 22.0 } else { 14.0 } * echelle;
    let c = if fonce { rgb(110, 60, 30) } else { rgb(240, 200, 140) };
    if rond {
        t.rond(x, y, r, c);
    } else {
        t.rect_rond(x - r, y - r, r * 2.0, r * 2.0, 3.0, c);
    }
    t.cercle(x, y, r, 1.5, gris(40));
    if creux {
        t.rond(x, y, r * 0.4, gris(30));
    }
}

impl Jeu for Quarto {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagnant.is_some() {
            let v = self.victoires;
            *self = Quarto { victoires: v, ..Quarto::new() };
            return;
        }
        let Some(s) = e.souris else { return };
        if let Some(p) = self.a_poser {
            let Some(k) = (0..16).find(|&k| {
                let (x, y) = Self::case(k);
                dist((s.x, s.y), (x, y)) < 30.0
            }) else { return };
            if self.plateau[k].is_some() {
                return;
            }
            self.plateau[k] = Some(p);
            self.a_poser = None;
            if quarto_ligne(&self.plateau).is_some() {
                self.gagnant = Some(1);
                self.victoires += 1;
                return;
            }
            if self.reste.is_empty() {
                self.gagnant = Some(0);
                return;
            }
            self.message = "Choisis la pièce que l'ordi devra poser (à droite)".into();
            return;
        }
        // je choisis la pièce de l'ordi
        let Some(i) = (0..self.reste.len()).find(|&i| {
            let (x, y) = Self::reserve(i);
            dist((s.x, s.y), (x, y)) < 22.0
        }) else { return };
        let p = self.reste.remove(i);
        // l'ordi pose : gagne s'il peut, sinon une case au hasard qui ne m'offre pas trop
        let k = self.gagnant_avec(p).unwrap_or_else(|| {
            let libres: Vec<usize> = (0..16).filter(|&k| self.plateau[k].is_none()).collect();
            libres[de(libres.len())]
        });
        self.plateau[k] = Some(p);
        if quarto_ligne(&self.plateau).is_some() {
            self.gagnant = Some(-1);
            return;
        }
        if self.reste.is_empty() {
            self.gagnant = Some(0);
            return;
        }
        // l'ordi me donne une pièce qui ne me fait pas gagner, si possible
        let sures: Vec<usize> = (0..self.reste.len()).filter(|&i| self.gagnant_avec(self.reste[i]).is_none()).collect();
        let i = if sures.is_empty() { de(self.reste.len()) } else { sures[de(sures.len())] };
        self.a_poser = Some(self.reste.remove(i));
        self.message = "Pose ta pièce".into();
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 80, 70));
        t.rond(235.0, 175.0, 170.0, rgb(150, 110, 70));
        let gagnante = quarto_ligne(&self.plateau);
        for k in 0..16 {
            let (x, y) = Self::case(k);
            t.rond(x, y, 28.0, rgb(120, 85, 50));
            if let Some(p) = self.plateau[k] {
                dessine_piece(t, x, y, p, 1.0);
            }
            if gagnante.is_some_and(|l| l.contains(&k)) {
                t.cercle(x, y, 30.0, 3.0, rgb(255, 255, 0));
            }
        }
        for (i, &p) in self.reste.iter().enumerate() {
            let (x, y) = Self::reserve(i);
            dessine_piece(t, x, y, p, 0.8);
        }
        if let Some(p) = self.a_poser {
            t.texte(510.0, 315.0, "À poser :", 14.0, Color32::WHITE);
            dessine_piece(t, 590.0, 315.0, p, 1.0);
        }
        t.texte(320.0, 370.0, &self.message, 15.0, Color32::WHITE);
        t.texte(320.0, 390.0, "Points communs : grande/petite, foncée/claire, ronde/carrée, creuse/pleine", 11.0, gris(200));
        if let Some(g) = self.gagnant {
            bravo(t, match g {
                1 => "Quarto ! Tu gagnes. Clique pour rejouer",
                -1 => "Quarto pour l'ordi. Clique pour rejouer",
                _ => "Plateau plein, match nul. Clique pour rejouer",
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

// ---------------- Tours de Hanoï ----------------

pub struct Hanoi {
    tiges: [Vec<u8>; 3],
    prise: Option<usize>,
    n: u8,
    coups: u32,
    temps: f32,
    gagne: bool,
    niveaux: i64,
}

impl Hanoi {
    pub fn new() -> Self {
        Self::avec(3, 0)
    }
    fn avec(n: u8, niveaux: i64) -> Self {
        Hanoi { tiges: [(1..=n).rev().collect(), vec![], vec![]], prise: None, n, coups: 0, temps: 0.0, gagne: false, niveaux }
    }
}

impl Jeu for Hanoi {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.gagne && self.coups > 0 {
            self.temps += dt;
        }
        if !e.clic {
            return;
        }
        if self.gagne {
            *self = Hanoi::avec((self.n + 1).min(9), self.niveaux);
            return;
        }
        let Some(s) = e.souris else { return };
        let t = ((s.x - 53.0) / 178.0).floor();
        if !(0.0..3.0).contains(&t) {
            return;
        }
        let t = t as usize;
        match self.prise {
            None => {
                if !self.tiges[t].is_empty() {
                    self.prise = Some(t);
                }
            }
            Some(de_) => {
                let d = *self.tiges[de_].last().unwrap();
                if de_ != t && self.tiges[t].last().is_none_or(|&h| h > d) {
                    self.tiges[de_].pop();
                    self.tiges[t].push(d);
                    self.coups += 1;
                    if self.tiges[2].len() == self.n as usize {
                        self.gagne = true;
                        self.niveaux += 1;
                    }
                }
                self.prise = None;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 34, 50));
        t.rect(40.0, 340.0, 560.0, 14.0, rgb(140, 100, 60));
        for k in 0..3 {
            let x = 142.0 + k as f32 * 178.0;
            t.rect(x - 4.0, 120.0, 8.0, 220.0, rgb(160, 120, 80));
            for (i, &d) in self.tiges[k].iter().enumerate() {
                let w = 30.0 + d as f32 * 15.0;
                let mut y = 340.0 - (i + 1) as f32 * 22.0;
                if self.prise == Some(k) && i == self.tiges[k].len() - 1 {
                    y = 90.0;
                }
                let c = Color32::from_rgb(80 + d * 18, 220 - d * 15, 120 + d * 12);
                t.rect_rond(x - w / 2.0, y, w, 20.0, 6.0, c);
            }
        }
        let mini = (1u32 << self.n) - 1;
        t.texte(320.0, 30.0, &format!("{} disques · {} coups (le minimum est {}) · {:.1} s", self.n, self.coups, mini, self.temps), 16.0, Color32::WHITE);
        if self.gagne {
            bravo(t, &format!("Tour déplacée en {} coups ! Clique pour {} disques", self.coups, (self.n + 1).min(9)));
        }
    }
    fn score(&self) -> i64 {
        self.niveaux
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- 2048 en variantes ----------------

pub struct Fusion {
    mode: u8,
    cases: Vec<(i32, i32)>,
    v: Vec<u32>,
    score: i64,
    appui: Option<(f32, f32)>,
    perdu: bool,
}

impl Fusion {
    pub fn new() -> Self {
        Self::mode(0, 0)
    }
    fn mode(mode: u8, score: i64) -> Self {
        let cases: Vec<(i32, i32)> = match mode {
            0 => (0..16).map(|k| (k % 4, k / 4)).collect(),
            1 => (0..25).map(|k| (k % 5, k / 5)).collect(),
            _ => {
                let mut c = vec![];
                for q in -2i32..=2 {
                    for r in -2i32..=2 {
                        if (q + r).abs() <= 2 {
                            c.push((q, r));
                        }
                    }
                }
                c
            }
        };
        let n = cases.len();
        let mut f = Fusion { mode, cases, v: vec![0; n], score, appui: None, perdu: false };
        f.ajouter();
        f.ajouter();
        f
    }
    fn ajouter(&mut self) {
        let libres: Vec<usize> = (0..self.v.len()).filter(|&k| self.v[k] == 0).collect();
        if !libres.is_empty() {
            self.v[libres[de(libres.len())]] = if rnd() < 0.9 { 2 } else { 4 };
        }
    }
    fn glisser(&mut self, d: (i32, i32), pour_de_vrai: bool) -> bool {
        let pos = |c: (i32, i32)| self.cases.iter().position(|x| *x == c);
        let mut v = self.v.clone();
        let mut bouge = false;
        let mut gain = 0;
        for k in 0..self.cases.len() {
            let c = self.cases[k];
            // début de ligne = la case la plus loin dans la direction
            if pos((c.0 + d.0, c.1 + d.1)).is_some() {
                continue;
            }
            let mut ligne = vec![k];
            let mut p = (c.0 - d.0, c.1 - d.1);
            while let Some(i) = pos(p) {
                ligne.push(i);
                p = (p.0 - d.0, p.1 - d.1);
            }
            let valeurs: Vec<u32> = ligne.iter().map(|&i| v[i]).filter(|x| *x != 0).collect();
            let mut res = vec![];
            let mut i = 0;
            while i < valeurs.len() {
                if i + 1 < valeurs.len() && valeurs[i] == valeurs[i + 1] {
                    res.push(valeurs[i] * 2);
                    gain += valeurs[i] * 2;
                    i += 2;
                } else {
                    res.push(valeurs[i]);
                    i += 1;
                }
            }
            for (j, &idx) in ligne.iter().enumerate() {
                let nv = res.get(j).copied().unwrap_or(0);
                if v[idx] != nv {
                    bouge = true;
                }
                v[idx] = nv;
            }
        }
        if pour_de_vrai && bouge {
            self.v = v;
            self.score += gain as i64;
        }
        bouge
    }
    fn directions(&self) -> Vec<(i32, i32)> {
        if self.mode == 2 {
            vec![(1, 0), (-1, 0), (1, -1), (-1, 1), (0, -1), (0, 1)]
        } else {
            vec![(1, 0), (-1, 0), (0, -1), (0, 1)]
        }
    }
    fn centre(&self, c: (i32, i32)) -> (f32, f32, f32) {
        match self.mode {
            0 => (220.0 + c.0 as f32 * 72.0, 90.0 + c.1 as f32 * 72.0, 32.0),
            1 => (200.0 + c.0 as f32 * 60.0, 80.0 + c.1 as f32 * 60.0, 27.0),
            _ => {
                let s = 38.0;
                (320.0 + s * 1.732 * (c.0 as f32 + c.1 as f32 / 2.0), 220.0 + s * 1.5 * c.1 as f32, s * 0.92)
            }
        }
    }
}

impl Jeu for Fusion {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if e.clic {
            if let Some(s) = e.souris {
                for m in 0..3u8 {
                    if dans(s.x, s.y, 10.0 + m as f32 * 100.0, 8.0, 92.0, 28.0) {
                        *self = Fusion::mode(m, 0);
                        return;
                    }
                }
                self.appui = Some((s.x, s.y));
            }
        }
        if self.perdu {
            return;
        }
        let mut dir = None;
        let m = e.solo;
        if self.mode == 2 {
            dir = match e.chiffre() {
                Some(4) => Some((-1, 0)),
                Some(6) => Some((1, 0)),
                Some(7) => Some((0, -1)),
                Some(9) => Some((1, -1)),
                Some(1) => Some((-1, 1)),
                Some(3) => Some((0, 1)),
                _ => None,
            };
            if m.appui[0] {
                dir = Some((-1, 0));
            }
            if m.appui[1] {
                dir = Some((1, 0));
            }
        } else if m.appui[0] {
            dir = Some((-1, 0));
        } else if m.appui[1] {
            dir = Some((1, 0));
        } else if m.appui[2] {
            dir = Some((0, -1));
        } else if m.appui[3] {
            dir = Some((0, 1));
        }
        if e.lache {
            if let (Some(a), Some(s)) = (self.appui.take(), e.souris) {
                let (dx, dy) = (s.x - a.0, s.y - a.1);
                if dx.abs() + dy.abs() > 30.0 {
                    if self.mode == 2 {
                        // la direction hexagonale la plus proche
                        let ang = dy.atan2(dx);
                        let choix = [(0.0, (1, 0)), (std::f32::consts::PI, (-1, 0)), (-1.047, (1, -1)), (2.094, (-1, 1)), (-2.094, (0, -1)), (1.047, (0, 1))];
                        let mut mieux = (f32::MAX, (1, 0));
                        for (a, d) in choix {
                            let ecart = ((ang - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
                            if ecart < mieux.0 {
                                mieux = (ecart, d);
                            }
                        }
                        dir = Some(mieux.1);
                    } else if dx.abs() > dy.abs() {
                        dir = Some((dx.signum() as i32, 0));
                    } else {
                        dir = Some((0, dy.signum() as i32));
                    }
                }
            }
        }
        if let Some(d) = dir {
            if self.glisser(d, true) {
                self.ajouter();
                if !self.directions().into_iter().any(|d| self.glisser(d, false)) {
                    self.perdu = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 246, 238));
        for (m, n) in ["4 × 4", "5 × 5", "Hexagone"].iter().enumerate() {
            let x = 10.0 + m as f32 * 100.0;
            t.rect_rond(x, 8.0, 92.0, 28.0, 6.0, if self.mode == m as u8 { rgb(240, 150, 60) } else { rgb(200, 190, 175) });
            t.texte(x + 46.0, 22.0, n, 14.0, Color32::WHITE);
        }
        let couleur = |v: u32| -> Color32 {
            match v {
                0 => rgb(205, 193, 180),
                2 => rgb(238, 228, 218),
                4 => rgb(237, 224, 200),
                8 => rgb(242, 177, 121),
                16 => rgb(245, 149, 99),
                32 => rgb(246, 124, 95),
                64 => rgb(246, 94, 59),
                128 => rgb(237, 207, 114),
                256 => rgb(237, 204, 97),
                512 => rgb(237, 200, 80),
                1024 => rgb(237, 197, 63),
                _ => rgb(60, 58, 50),
            }
        };
        for (k, &c) in self.cases.iter().enumerate() {
            let (x, y, r) = self.centre(c);
            let v = self.v[k];
            if self.mode == 2 {
                let pts: Vec<(f32, f32)> = (0..6).map(|i| {
                    let a = std::f32::consts::PI / 3.0 * i as f32 + std::f32::consts::PI / 6.0;
                    (x + a.cos() * r, y + a.sin() * r)
                }).collect();
                t.poly(&pts, couleur(v));
            } else {
                t.rect_rond(x - r, y - r, r * 2.0, r * 2.0, 6.0, couleur(v));
            }
            if v > 0 {
                let taille = if v >= 1000 { r * 0.55 } else { r * 0.75 };
                t.texte(x, y, &v.to_string(), taille, if v <= 4 { gris(90) } else { Color32::WHITE });
            }
        }
        t.texte(520.0, 22.0, &format!("Score {}", self.score), 18.0, gris(80));
        if self.mode == 2 {
            t.texte(520.0, 360.0, "Pavé : 7 9", 13.0, gris(110));
            t.texte(520.0, 376.0, "4 ◀ ▶ 6", 13.0, gris(110));
            t.texte(520.0, 392.0, "1 3", 13.0, gris(110));
        }
        if self.perdu {
            bravo(t, "Plus aucun coup possible. Choisis un mode en haut pour rejouer");
        }
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Lumières à éteindre ----------------

pub struct Lumieres {
    g: [bool; 25],
    coups: u32,
    niveau: u32,
    gagne: bool,
}

impl Lumieres {
    pub fn new() -> Self {
        let mut l = Lumieres { g: [false; 25], coups: 0, niveau: 1, gagne: false };
        l.generer();
        l
    }
    fn appuyer(g: &mut [bool; 25], k: usize) {
        let (x, y) = (k % 5, k / 5);
        g[k] = !g[k];
        if x > 0 { g[k - 1] = !g[k - 1]; }
        if x < 4 { g[k + 1] = !g[k + 1]; }
        if y > 0 { g[k - 5] = !g[k - 5]; }
        if y < 4 { g[k + 5] = !g[k + 5]; }
    }
    fn generer(&mut self) {
        self.g = [false; 25];
        while self.g.iter().all(|x| !x) {
            for _ in 0..(3 + self.niveau as usize).min(15) {
                Self::appuyer(&mut self.g, de(25));
            }
        }
        self.coups = 0;
        self.gagne = false;
    }
}

impl Jeu for Lumieres {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.gagne {
            self.niveau += 1;
            self.generer();
            return;
        }
        let (ox, oy, c) = cadre(5, 5, 170.0, 40.0, 300.0, 300.0);
        if let Some((x, y)) = case_sous(e, ox, oy, c, 5, 5) {
            Self::appuyer(&mut self.g, y * 5 + x);
            self.coups += 1;
            if self.g.iter().all(|x| !x) {
                self.gagne = true;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(20, 20, 30));
        let (ox, oy, c) = cadre(5, 5, 170.0, 40.0, 300.0, 300.0);
        for k in 0..25 {
            let (x, y) = (ox + (k % 5) as f32 * c + c / 2.0, oy + (k / 5) as f32 * c + c / 2.0);
            if self.g[k] {
                t.rond(x, y, c * 0.48, Color32::from_rgba_unmultiplied(255, 220, 80, 50));
                t.rond(x, y, c * 0.38, rgb(255, 225, 90));
            } else {
                t.rond(x, y, c * 0.38, rgb(50, 50, 70));
            }
        }
        t.texte(320.0, 20.0, &format!("Niveau {} · {} coups", self.niveau, self.coups), 16.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Tout est éteint ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Mots en chaîne ----------------

pub struct MotsChaine {
    mots: Vec<(String, bool)>,
    saisie: String,
    temps: f32,
    vies: u32,
    message: String,
    score: i64,
}

impl MotsChaine {
    pub fn new() -> Self {
        let depart = ["MAISON", "SOLEIL", "JARDIN", "CHAPEAU", "TORTUE", "BATEAU", "MUSIQUE", "POMME"][de(8)];
        MotsChaine { mots: vec![(depart.to_string(), false)], saisie: String::new(), temps: 20.0, vies: 3, message: "Tape un mot qui commence par la dernière lettre, puis Entrée".into(), score: 0 }
    }
    fn lettre(&self) -> char {
        self.mots.last().unwrap().0.chars().last().unwrap()
    }
    fn coup_ordi(&mut self) {
        let l = self.lettre();
        let deja: Vec<&String> = self.mots.iter().map(|m| &m.0).collect();
        let candidats: Vec<String> = crate::jeux_mots::COURANTS
            .lines()
            .map(crate::jeux_mots::sans_accents)
            .filter(|m| m.len() >= 4 && m.len() <= 9 && m.starts_with(l) && !deja.contains(&m))
            .collect();
        if candidats.is_empty() {
            self.message = format!("L'ordi ne trouve pas de mot en {l} : +5 points !");
            self.score += 5;
            let depart = ["ARBRE", "LUNE", "ORANGE", "TIGRE", "NUAGE"][de(5)];
            self.mots.push((depart.to_string(), false));
        } else {
            let m = candidats[de(candidats.len())].clone();
            self.mots.push((m, false));
        }
        self.temps = 20.0;
    }
}

impl Jeu for MotsChaine {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        for c in e.texte.chars() {
            if c.is_alphabetic() && self.saisie.len() < 20 {
                self.saisie.push(sans_accent(c).to_ascii_uppercase());
            }
        }
        if e.efface {
            self.saisie.pop();
        }
        if self.temps <= 0.0 {
            self.vies = self.vies.saturating_sub(1);
            self.message = "Trop tard ! L'ordi rejoue.".into();
            self.saisie.clear();
            self.coup_ordi();
            return;
        }
        if e.j2.action() && !self.saisie.is_empty() {
            let m = std::mem::take(&mut self.saisie);
            let l = self.lettre();
            if !m.starts_with(l) {
                self.message = format!("Il faut commencer par {l}");
            } else if m.len() < 3 {
                self.message = "Au moins 3 lettres".into();
            } else if self.mots.iter().any(|x| x.0 == m) {
                self.message = "Déjà utilisé !".into();
            } else if !crate::jeux_mots::existe(&m) {
                self.message = format!("« {m} » n'est pas dans le dictionnaire");
                self.vies = self.vies.saturating_sub(1);
            } else {
                self.score += m.len() as i64;
                self.mots.push((m, true));
                self.message = "Bien joué !".into();
                self.coup_ordi();
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(32, 40, 70));
        let debut = self.mots.len().saturating_sub(9);
        for (i, (m, moi)) in self.mots[debut..].iter().enumerate() {
            let y = 40.0 + i as f32 * 28.0;
            let (x, c) = if *moi { (420.0, rgb(120, 220, 255)) } else { (220.0, rgb(255, 200, 120)) };
            t.texte(x, y, m, 20.0, c);
        }
        let l = self.lettre();
        t.rect_rond(140.0, 300.0, 360.0, 44.0, 8.0, rgb(240, 240, 250));
        t.texte(320.0, 322.0, &format!("{}▏", if self.saisie.is_empty() { format!("{l}…") } else { self.saisie.clone() }), 22.0, gris(30));
        t.texte(320.0, 360.0, &self.message, 14.0, Color32::WHITE);
        t.jauge(140.0, 380.0, 360.0, 8.0, self.temps / 20.0, if self.temps < 5.0 { rgb(255, 80, 80) } else { rgb(100, 220, 120) });
        t.texte_g(20.0, 20.0, &format!("❤ {}", self.vies), 16.0, Color32::WHITE);
        t.texte(220.0, 20.0, "Ordi", 13.0, gris(180));
        t.texte(420.0, 20.0, "Toi", 13.0, gris(180));
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
}

// ---------------- Traversées de rivière ----------------

pub struct Traversee {
    enigme: usize,
    /// rive de chaque personnage (0 gauche, 1 droite) et s'il est dans la barque
    rive: Vec<u8>,
    barque: Vec<usize>,
    cote: u8,
    temps: u32,
    message: String,
    perdu: bool,
    resolues: i64,
    gagne: bool,
}

const ENIGMES: [(&str, &[&str]); 3] = [
    ("Le passeur, le loup, la chèvre et le chou. Sans le passeur, le loup mange la chèvre et la chèvre mange le chou. La barque porte le passeur et une chose.", &["🧑 Passeur", "🐺 Loup", "🐐 Chèvre", "🥬 Chou"]),
    ("3 explorateurs et 3 ogres. La barque porte 2 personnes. Si sur une rive les ogres sont plus nombreux que les explorateurs, ils les mangent !", &["🧭 Explorateur", "🧭 Explorateur", "🧭 Explorateur", "👹 Ogre", "👹 Ogre", "👹 Ogre"]),
    ("4 amis doivent passer un pont la nuit avec une seule lampe. Ils marchent en 1, 2, 5 et 10 minutes, au plus 2 à la fois, au rythme du plus lent. Il faut tout faire en 17 minutes.", &["🏃 Léa (1)", "🚶 Tom (2)", "🧓 Zoé (5)", "🐢 Max (10)"]),
];

impl Traversee {
    pub fn new() -> Self {
        Self::enigme(0, 0)
    }
    fn enigme(n: usize, resolues: i64) -> Self {
        let k = ENIGMES[n].1.len();
        Traversee { enigme: n, rive: vec![0; k], barque: vec![], cote: 0, temps: 0, message: ENIGMES[n].0.to_string(), perdu: false, resolues, gagne: false }
    }
    fn place(&self, i: usize) -> (f32, f32) {
        if let Some(p) = self.barque.iter().position(|&b| b == i) {
            let bx = if self.cote == 0 { 220.0 } else { 360.0 };
            return (bx + p as f32 * 60.0, 250.0);
        }
        let meme: Vec<usize> = (0..self.rive.len()).filter(|&j| self.rive[j] == self.rive[i] && !self.barque.contains(&j)).collect();
        let r = meme.iter().position(|&j| j == i).unwrap_or(0);
        let x = if self.rive[i] == 0 { 70.0 } else { 570.0 };
        (x, 110.0 + r as f32 * 42.0)
    }
    fn capacite(&self) -> usize {
        2
    }
    fn traverser(&mut self) {
        if self.barque.is_empty() {
            self.message = "Il faut au moins quelqu'un dans la barque".into();
            return;
        }
        if self.enigme == 0 && !self.barque.contains(&0) {
            self.message = "Seul le passeur sait ramer !".into();
            return;
        }
        let nouveau = 1 - self.cote;
        if self.enigme == 2 {
            let durees = [1, 2, 5, 10];
            self.temps += self.barque.iter().map(|&i| durees[i]).max().unwrap();
        }
        for &i in &self.barque {
            self.rive[i] = nouveau;
        }
        self.barque.clear();
        self.cote = nouveau;
        // contrôles
        match self.enigme {
            0 => {
                for r in 0..2u8 {
                    if self.rive[0] != r {
                        let la = |i: usize| self.rive[i] == r;
                        if la(1) && la(2) {
                            self.perdu = true;
                            self.message = "Le loup a mangé la chèvre ! Clique pour recommencer".into();
                        } else if la(2) && la(3) {
                            self.perdu = true;
                            self.message = "La chèvre a mangé le chou ! Clique pour recommencer".into();
                        }
                    }
                }
            }
            1 => {
                for r in 0..2u8 {
                    let e = (0..3).filter(|&i| self.rive[i] == r).count();
                    let o = (3..6).filter(|&i| self.rive[i] == r).count();
                    if e > 0 && o > e {
                        self.perdu = true;
                        self.message = "Les ogres ont mangé les explorateurs ! Clique pour recommencer".into();
                    }
                }
            }
            _ => {
                if self.temps > 17 {
                    self.perdu = true;
                    self.message = format!("{} minutes : la lampe s'est éteinte ! Clique pour recommencer", self.temps);
                }
            }
        }
        if !self.perdu && self.rive.iter().all(|r| *r == 1) {
            self.gagne = true;
            self.resolues += 1;
            self.message = "Bravo, tout le monde est passé ! Clique pour l'énigme suivante".into();
        }
    }
}

impl Jeu for Traversee {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.perdu {
            *self = Traversee::enigme(self.enigme, self.resolues);
            return;
        }
        if self.gagne {
            *self = Traversee::enigme((self.enigme + 1) % 3, self.resolues);
            return;
        }
        let Some(s) = e.souris else { return };
        for m in 0..3 {
            if dans(s.x, s.y, 140.0 + m as f32 * 125.0, 4.0, 115.0, 24.0) {
                *self = Traversee::enigme(m, self.resolues);
                return;
            }
        }
        if dans(s.x, s.y, 260.0, 310.0, 120.0, 36.0) {
            self.traverser();
            return;
        }
        for i in 0..self.rive.len() {
            let (x, y) = self.place(i);
            if dans(s.x, s.y, x - 50.0, y - 16.0, 100.0, 32.0) {
                if let Some(p) = self.barque.iter().position(|&b| b == i) {
                    self.barque.remove(p);
                } else if self.rive[i] == self.cote && self.barque.len() < self.capacite() {
                    self.barque.push(i);
                }
                return;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 190, 120));
        t.rect(130.0, 60.0, 380.0, 340.0, rgb(60, 130, 200));
        if self.enigme == 2 {
            t.rect(130.0, 240.0, 380.0, 20.0, rgb(140, 100, 60));
        }
        for (m, nom) in ["Loup, chèvre, chou", "Explorateurs, ogres", "Le pont et la lampe"].iter().enumerate() {
            let x = 140.0 + m as f32 * 125.0;
            t.rect_rond(x, 4.0, 115.0, 24.0, 5.0, if self.enigme == m { rgb(255, 200, 80) } else { rgb(230, 230, 230) });
            t.texte(x + 57.0, 16.0, nom, 11.0, gris(30));
        }
        let bx = if self.cote == 0 { 200.0 } else { 340.0 };
        if self.enigme == 2 {
            t.texte(bx + 50.0, 215.0, "🔦", 22.0, Color32::WHITE);
        } else {
            t.poly(&[(bx, 235.0), (bx + 140.0, 235.0), (bx + 120.0, 270.0), (bx + 20.0, 270.0)], rgb(150, 100, 50));
        }
        let noms = ENIGMES[self.enigme].1;
        for (i, n) in noms.iter().enumerate() {
            let (x, y) = self.place(i);
            t.rect_rond(x - 50.0, y - 16.0, 100.0, 32.0, 8.0, rgb(250, 245, 230));
            t.texte(x, y, n, 13.0, gris(30));
        }
        t.rect_rond(260.0, 310.0, 120.0, 36.0, 8.0, rgb(240, 140, 50));
        t.texte(320.0, 328.0, "Traverser ➜", 16.0, Color32::WHITE);
        if self.enigme == 2 {
            t.texte(320.0, 80.0, &format!("{} minutes sur 17", self.temps), 16.0, Color32::WHITE);
        }
        // énoncé sur deux lignes
        let mots: Vec<&str> = self.message.split(' ').collect();
        let moitie = mots.len() / 2;
        let (l1, l2) = if self.message.len() > 70 { (mots[..moitie].join(" "), mots[moitie..].join(" ")) } else { (self.message.clone(), String::new()) };
        t.rect(0.0, 355.0, L, 45.0, Color32::from_black_alpha(150));
        t.texte(320.0, 368.0, &l1, 12.0, Color32::WHITE);
        t.texte(320.0, 387.0, &l2, 12.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.resolues
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Cryptogrammes ----------------

const PROVERBES: [&str; 30] = [
    "PETIT A PETIT L OISEAU FAIT SON NID",
    "IL NE FAUT PAS VENDRE LA PEAU DE L OURS AVANT DE L AVOIR TUE",
    "QUI VA LENTEMENT VA SUREMENT",
    "LES CHIENS NE FONT PAS DES CHATS",
    "APRES LA PLUIE LE BEAU TEMPS",
    "L HABIT NE FAIT PAS LE MOINE",
    "TOUT VIENT A POINT A QUI SAIT ATTENDRE",
    "UNE HIRONDELLE NE FAIT PAS LE PRINTEMPS",
    "QUAND LE CHAT N EST PAS LA LES SOURIS DANSENT",
    "IL NE FAUT JAMAIS DIRE FONTAINE JE NE BOIRAI PAS DE TON EAU",
    "LA NUIT PORTE CONSEIL",
    "LOIN DES YEUX LOIN DU COEUR",
    "MIEUX VAUT TARD QUE JAMAIS",
    "PIERRE QUI ROULE N AMASSE PAS MOUSSE",
    "QUI SEME LE VENT RECOLTE LA TEMPETE",
    "RIEN NE SERT DE COURIR IL FAUT PARTIR A POINT",
    "TEL PERE TEL FILS",
    "LES BONS COMPTES FONT LES BONS AMIS",
    "IL FAUT BATTRE LE FER PENDANT QU IL EST CHAUD",
    "C EST EN FORGEANT QU ON DEVIENT FORGERON",
    "L UNION FAIT LA FORCE",
    "QUI NE TENTE RIEN N A RIEN",
    "LES PETITS RUISSEAUX FONT LES GRANDES RIVIERES",
    "CHAT ECHAUDE CRAINT L EAU FROIDE",
    "IL N Y A PAS DE FUMEE SANS FEU",
    "LA CURIOSITE EST UN VILAIN DEFAUT",
    "VOULOIR C EST POUVOIR",
    "AIDE TOI LE CIEL T AIDERA",
    "UN TIENS VAUT MIEUX QUE DEUX TU L AURAS",
    "ON NE FAIT PAS D OMELETTE SANS CASSER DES OEUFS",
];

pub struct Cryptogramme {
    phrase: Vec<u8>,
    code: [u8; 26],
    devine: [Option<u8>; 26],
    donnees: Vec<u8>,
    choisie: Option<u8>,
    gagne: bool,
    resolus: i64,
}

impl Cryptogramme {
    pub fn new() -> Self {
        let mut c = Cryptogramme { phrase: vec![], code: [0; 26], devine: [None; 26], donnees: vec![], choisie: None, gagne: false, resolus: 0 };
        c.generer();
        c
    }
    fn generer(&mut self) {
        self.phrase = PROVERBES[de(PROVERBES.len())].bytes().collect();
        // permutation sans point fixe
        loop {
            let mut p: Vec<u8> = (0..26).collect();
            for i in (1..26).rev() {
                p.swap(i, de(i + 1));
            }
            if (0..26).all(|i| p[i] != i as u8) {
                self.code.copy_from_slice(&p);
                break;
            }
        }
        self.devine = [None; 26];
        let lettres: Vec<u8> = self.lettres();
        self.donnees = (0..2).map(|_| lettres[de(lettres.len())]).collect();
        for &l in &self.donnees {
            self.devine[self.code[l as usize] as usize] = Some(l);
        }
        self.choisie = None;
        self.gagne = false;
    }
    fn lettres(&self) -> Vec<u8> {
        let mut v: Vec<u8> = self.phrase.iter().filter(|c| c.is_ascii_uppercase()).map(|c| c - b'A').collect();
        v.sort();
        v.dedup();
        v
    }
    /// Positions (x, y) de chaque caractère, avec retour à la ligne entre les mots.
    fn mise_en_page(&self) -> Vec<(f32, f32)> {
        let mut pos = vec![];
        let (mut x, mut y) = (30.0, 60.0);
        let largeur = 26.0;
        let mots: Vec<&[u8]> = self.phrase.split(|c| *c == b' ').collect();
        for (i, m) in mots.iter().enumerate() {
            if x + m.len() as f32 * largeur > L - 30.0 {
                x = 30.0;
                y += 70.0;
            }
            for _ in 0..m.len() {
                pos.push((x, y));
                x += largeur;
            }
            if i + 1 < mots.len() {
                pos.push((x, y));
                x += largeur;
            }
        }
        pos
    }
}

impl Jeu for Cryptogramme {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        if e.clic {
            if let Some(s) = e.souris {
                let pos = self.mise_en_page();
                self.choisie = None;
                for (i, &(x, y)) in pos.iter().enumerate() {
                    let c = self.phrase[i];
                    if c.is_ascii_uppercase() && dans(s.x, s.y, x, y - 10.0, 24.0, 52.0) {
                        self.choisie = Some(self.code[(c - b'A') as usize]);
                    }
                }
            }
        }
        if let Some(k) = self.choisie {
            if let Some(l) = e.lettre() {
                let l = l as u8 - b'A';
                // une vraie lettre ne peut servir qu'une fois
                for d in &mut self.devine {
                    if *d == Some(l) {
                        *d = None;
                    }
                }
                self.devine[k as usize] = Some(l);
            }
            if e.efface {
                self.devine[k as usize] = None;
            }
        }
        if self.lettres().iter().all(|&l| self.devine[self.code[l as usize] as usize] == Some(l)) {
            self.gagne = true;
            self.resolus += 1;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 238, 220));
        let pos = self.mise_en_page();
        for (i, &(x, y)) in pos.iter().enumerate() {
            let c = self.phrase[i];
            if !c.is_ascii_uppercase() {
                continue;
            }
            let k = self.code[(c - b'A') as usize];
            let choisie = self.choisie == Some(k);
            t.rect_rond(x, y, 22.0, 26.0, 3.0, if choisie { rgb(255, 230, 120) } else { Color32::WHITE });
            if let Some(d) = self.devine[k as usize] {
                t.texte(x + 11.0, y + 13.0, &((b'A' + d) as char).to_string(), 18.0, rgb(30, 60, 160));
            }
            t.texte(x + 11.0, y + 36.0, &((b'A' + k) as char).to_string(), 13.0, gris(110));
        }
        t.texte(320.0, 20.0, "En gris : la lettre codée. Au-dessus : ce que tu proposes.", 14.0, gris(80));
        if self.gagne {
            bravo(t, "Proverbe décodé ! Clique pour un autre");
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Devine qui ----------------

#[derive(Clone, Copy)]
struct Tete {
    cheveux: u8,
    lunettes: bool,
    chapeau: bool,
    barbe: bool,
    yeux_bleus: bool,
    sourire: bool,
    boucles: bool,
    nom: usize,
}

const PRENOMS: [&str; 24] = ["Léa", "Tom", "Zoé", "Max", "Inès", "Hugo", "Emma", "Noé", "Lina", "Paul", "Jade", "Adam", "Rose", "Liam", "Mia", "Sam", "Nina", "Léo", "Alice", "Gabin", "Lou", "Yanis", "Clara", "Enzo"];
const CHEVEUX: [(&str, Color32); 4] = [("blonds", Color32::from_rgb(240, 210, 90)), ("bruns", Color32::from_rgb(90, 55, 30)), ("roux", Color32::from_rgb(210, 90, 30)), ("gris", Color32::from_rgb(170, 170, 175))];

const QUESTIONS: [&str; 10] = ["Cheveux blonds ?", "Cheveux bruns ?", "Cheveux roux ?", "Cheveux gris ?", "Des lunettes ?", "Un chapeau ?", "Une barbe ?", "Les yeux bleus ?", "Il ou elle sourit ?", "Des boucles d'oreilles ?"];

fn repond(t: &Tete, q: usize) -> bool {
    match q {
        0..=3 => t.cheveux == q as u8,
        4 => t.lunettes,
        5 => t.chapeau,
        6 => t.barbe,
        7 => t.yeux_bleus,
        8 => t.sourire,
        _ => t.boucles,
    }
}

pub struct DevineQui {
    tetes: Vec<Tete>,
    baissees: [bool; 24],
    secret: usize,
    questions: Vec<(usize, bool)>,
    devine: bool,
    resultat: Option<bool>,
    victoires: i64,
}

impl DevineQui {
    pub fn new() -> Self {
        let tetes = (0..24).map(|i| Tete { cheveux: de(4) as u8, lunettes: rnd() < 0.3, chapeau: rnd() < 0.25, barbe: rnd() < 0.25, yeux_bleus: rnd() < 0.4, sourire: rnd() < 0.5, boucles: rnd() < 0.3, nom: i }).collect();
        DevineQui { tetes, baissees: [false; 24], secret: de(24), questions: vec![], devine: false, resultat: None, victoires: 0 }
    }
    fn case(i: usize) -> (f32, f32) {
        (10.0 + (i % 6) as f32 * 66.0, 10.0 + (i / 6) as f32 * 92.0)
    }
}

impl Jeu for DevineQui {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic {
            return;
        }
        if self.resultat.is_some() {
            let v = self.victoires;
            *self = DevineQui { victoires: v, ..DevineQui::new() };
            return;
        }
        let Some(s) = e.souris else { return };
        for q in 0..QUESTIONS.len() {
            if dans(s.x, s.y, 410.0, 8.0 + q as f32 * 30.0, 220.0, 26.0) && !self.questions.iter().any(|x| x.0 == q) {
                let r = repond(&self.tetes[self.secret], q);
                self.questions.push((q, r));
            }
        }
        if dans(s.x, s.y, 410.0, 320.0, 220.0, 32.0) {
            self.devine = !self.devine;
        }
        for i in 0..24 {
            let (x, y) = Self::case(i);
            if dans(s.x, s.y, x, y, 60.0, 86.0) {
                if self.devine {
                    let ok = i == self.secret;
                    self.resultat = Some(ok);
                    if ok {
                        self.victoires += 1;
                    }
                } else {
                    self.baissees[i] = !self.baissees[i];
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 90, 160));
        for (i, te) in self.tetes.iter().enumerate() {
            let (x, y) = Self::case(i);
            if self.baissees[i] && self.resultat.is_none() {
                t.rect_rond(x, y + 60.0, 60.0, 26.0, 4.0, rgb(40, 60, 120));
                continue;
            }
            let secret = self.resultat.is_some() && i == self.secret;
            t.rect_rond(x, y, 60.0, 86.0, 5.0, if secret { rgb(255, 230, 120) } else { rgb(235, 240, 250) });
            let (cx, cy) = (x + 30.0, y + 36.0);
            let cheveux = CHEVEUX[te.cheveux as usize].1;
            t.rond(cx, cy - 6.0, 21.0, cheveux);
            t.rond(cx, cy + 2.0, 17.0, rgb(250, 215, 180));
            let yeux = if te.yeux_bleus { rgb(50, 120, 230) } else { rgb(100, 60, 30) };
            t.rond(cx - 6.0, cy - 1.0, 2.5, yeux);
            t.rond(cx + 6.0, cy - 1.0, 2.5, yeux);
            if te.lunettes {
                t.cercle(cx - 6.0, cy - 1.0, 5.0, 1.5, gris(30));
                t.cercle(cx + 6.0, cy - 1.0, 5.0, 1.5, gris(30));
                t.trait_(cx - 1.0, cy - 1.0, cx + 1.0, cy - 1.0, 1.5, gris(30));
            }
            if te.sourire {
                t.ligne(&[(cx - 6.0, cy + 8.0), (cx, cy + 12.0), (cx + 6.0, cy + 8.0)], 1.5, rgb(160, 40, 40));
            } else {
                t.trait_(cx - 5.0, cy + 10.0, cx + 5.0, cy + 10.0, 1.5, rgb(160, 40, 40));
            }
            if te.barbe {
                t.poly(&[(cx - 14.0, cy + 6.0), (cx + 14.0, cy + 6.0), (cx, cy + 22.0)], cheveux);
                t.ligne(&[(cx - 6.0, cy + 8.0), (cx, cy + 12.0), (cx + 6.0, cy + 8.0)], 1.5, rgb(160, 40, 40));
            }
            if te.chapeau {
                t.rect(cx - 22.0, cy - 20.0, 44.0, 5.0, rgb(40, 40, 60));
                t.rect(cx - 13.0, cy - 34.0, 26.0, 15.0, rgb(40, 40, 60));
            }
            if te.boucles {
                t.rond(cx - 17.0, cy + 8.0, 2.5, rgb(255, 210, 0));
                t.rond(cx + 17.0, cy + 8.0, 2.5, rgb(255, 210, 0));
            }
            t.texte(cx, y + 76.0, PRENOMS[te.nom], 11.0, gris(30));
        }
        for (q, texte) in QUESTIONS.iter().enumerate() {
            let rep = self.questions.iter().find(|x| x.0 == q);
            let c = match rep {
                Some((_, true)) => rgb(90, 180, 90),
                Some((_, false)) => rgb(190, 80, 80),
                None => rgb(230, 230, 240),
            };
            t.rect_rond(410.0, 8.0 + q as f32 * 30.0, 220.0, 26.0, 5.0, c);
            let suffixe = match rep {
                Some((_, true)) => " Oui",
                Some((_, false)) => " Non",
                None => "",
            };
            t.texte(520.0, 21.0 + q as f32 * 30.0, &format!("{texte}{suffixe}"), 13.0, gris(30));
        }
        t.rect_rond(410.0, 320.0, 220.0, 32.0, 6.0, if self.devine { rgb(255, 160, 40) } else { rgb(250, 210, 120) });
        t.texte(520.0, 336.0, if self.devine { "Clique le visage !" } else { "🎯 Je devine" }, 15.0, gris(30));
        t.texte(520.0, 368.0, &format!("{} question(s)", self.questions.len()), 13.0, Color32::WHITE);
        if let Some(ok) = self.resultat {
            bravo(t, &if ok { format!("Oui, c'était {} ! Clique pour rejouer", PRENOMS[self.tetes[self.secret].nom]) } else { format!("Raté, c'était {}. Clique pour rejouer", PRENOMS[self.tetes[self.secret].nom]) });
        }
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Énigme d'Einstein ----------------

const ATTRIBUTS: [(&str, [&str; 4]); 4] = [
    ("Couleur", ["rouge", "verte", "bleue", "jaune"]),
    ("Prénom", ["Léa", "Tom", "Zoé", "Max"]),
    ("Boisson", ["thé", "café", "lait", "jus"]),
    ("Animal", ["chat", "chien", "poisson", "oiseau"]),
];

/// sol[a][maison] = valeur
type Sol = [[u8; 4]; 4];

#[derive(Clone, Copy)]
enum Indice {
    Maison(usize, u8, usize),
    Ensemble(usize, u8, usize, u8),
    AGauche(usize, u8, usize, u8),
    ACote(usize, u8, usize, u8),
    PasEnsemble(usize, u8, usize, u8),
}

fn maison_de(s: &Sol, a: usize, v: u8) -> usize {
    s[a].iter().position(|x| *x == v).unwrap()
}

fn vrai(s: &Sol, i: &Indice) -> bool {
    match *i {
        Indice::Maison(a, v, m) => s[a][m] == v,
        Indice::Ensemble(a, v, b, w) => maison_de(s, a, v) == maison_de(s, b, w),
        Indice::AGauche(a, v, b, w) => maison_de(s, a, v) + 1 == maison_de(s, b, w),
        Indice::ACote(a, v, b, w) => (maison_de(s, a, v) as i32 - maison_de(s, b, w) as i32).abs() == 1,
        Indice::PasEnsemble(a, v, b, w) => maison_de(s, a, v) != maison_de(s, b, w),
    }
}

fn nom_attr(a: usize, v: u8) -> String {
    let n = ATTRIBUTS[a].1[v as usize];
    match a {
        0 => format!("la maison {n}"),
        1 => n.to_string(),
        2 => format!("qui boit du {n}"),
        _ => format!("qui a le {n}"),
    }
}

fn texte_indice(i: &Indice) -> String {
    match *i {
        Indice::Maison(a, v, m) => format!("{} : maison n°{}", majuscule(&nom_attr(a, v)), m + 1),
        Indice::Ensemble(a, v, b, w) => format!("{} et {} : même maison", majuscule(&nom_attr(a, v)), nom_attr(b, w)),
        Indice::AGauche(a, v, b, w) => format!("{} est juste à gauche de {}", majuscule(&nom_attr(a, v)), nom_attr(b, w)),
        Indice::ACote(a, v, b, w) => format!("{} est voisin de {}", majuscule(&nom_attr(a, v)), nom_attr(b, w)),
        Indice::PasEnsemble(a, v, b, w) => format!("{} n'est pas avec {}", majuscule(&nom_attr(a, v)), nom_attr(b, w)),
    }
}

fn majuscule(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn permutations() -> Vec<[u8; 4]> {
    let mut v = vec![];
    for a in 0..4u8 {
        for b in 0..4u8 {
            for c in 0..4u8 {
                for d in 0..4u8 {
                    let p = [a, b, c, d];
                    let mut s = p;
                    s.sort();
                    if s == [0, 1, 2, 3] {
                        v.push(p);
                    }
                }
            }
        }
    }
    v
}

pub struct Einstein {
    sol: Sol,
    indices: Vec<Indice>,
    jeu: [[Option<u8>; 4]; 4],
    gagne: bool,
    resolus: i64,
}

impl Einstein {
    pub fn new() -> Self {
        let mut e = Einstein { sol: [[0; 4]; 4], indices: vec![], jeu: [[None; 4]; 4], gagne: false, resolus: 0 };
        e.generer();
        e
    }
    fn generer(&mut self) {
        let perms = permutations();
        let sol: Sol = [perms[de(24)], perms[de(24)], perms[de(24)], perms[de(24)]];
        let mut candidats: Vec<Sol> = vec![];
        for a in &perms {
            for b in &perms {
                for c in &perms {
                    for d in &perms {
                        candidats.push([*a, *b, *c, *d]);
                    }
                }
            }
        }
        let mut indices = vec![];
        while candidats.len() > 1 && indices.len() < 40 {
            let a = de(4);
            let mut b = de(4);
            if b == a {
                b = (a + 1) % 4;
            }
            let (va, vb) = (de(4) as u8, de(4) as u8);
            let ind = match de(10) {
                0 | 1 => Indice::Maison(a, va, maison_de(&sol, a, va)),
                2..=4 => Indice::Ensemble(a, va, b, sol[b][maison_de(&sol, a, va)]),
                5 | 6 => Indice::AGauche(a, va, b, vb),
                7 | 8 => Indice::ACote(a, va, b, vb),
                _ => Indice::PasEnsemble(a, va, b, vb),
            };
            if !vrai(&sol, &ind) {
                continue;
            }
            let avant = candidats.len();
            candidats.retain(|s| vrai(s, &ind));
            if candidats.len() < avant {
                indices.push(ind);
            }
        }
        if candidats.len() != 1 || indices.len() > 16 {
            return self.generer();
        }
        self.sol = sol;
        self.indices = indices;
        self.jeu = [[None; 4]; 4];
        self.gagne = false;
    }
}

impl Jeu for Einstein {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if !e.clic && !e.clic_droit {
            return;
        }
        if self.gagne {
            if e.clic {
                self.generer();
            }
            return;
        }
        let Some(s) = e.souris else { return };
        let (ox, oy, cw, ch) = (70.0, 50.0, 62.0, 40.0);
        let (c, r) = ((s.x - ox) / cw, (s.y - oy) / ch);
        if c >= 0.0 && r >= 0.0 && c < 4.0 && r < 4.0 {
            let (m, a) = (c as usize, r as usize);
            let v = &mut self.jeu[a][m];
            *v = if e.clic {
                match *v {
                    None => Some(0),
                    Some(3) => None,
                    Some(x) => Some(x + 1),
                }
            } else {
                None
            };
            if (0..4).all(|a| (0..4).all(|m| self.jeu[a][m] == Some(self.sol[a][m]))) {
                self.gagne = true;
                self.resolus += 1;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 247, 240));
        let (ox, oy, cw, ch) = (70.0, 50.0, 62.0, 40.0);
        for m in 0..4 {
            t.texte(ox + (m as f32 + 0.5) * cw, oy - 14.0, &format!("Maison {}", m + 1), 12.0, gris(60));
        }
        for a in 0..4 {
            t.texte(ox - 34.0, oy + (a as f32 + 0.5) * ch, ATTRIBUTS[a].0, 12.0, gris(60));
            for m in 0..4 {
                let (x, y) = (ox + m as f32 * cw, oy + a as f32 * ch);
                t.rect(x + 1.0, y + 1.0, cw - 2.0, ch - 2.0, Color32::WHITE);
                t.cadre(x + 1.0, y + 1.0, cw - 2.0, ch - 2.0, 1.0, gris(180));
                if let Some(v) = self.jeu[a][m] {
                    t.texte(x + cw / 2.0, y + ch / 2.0, ATTRIBUTS[a].1[v as usize], 13.0, rgb(30, 60, 160));
                }
            }
        }
        t.texte(170.0, 230.0, "Clique une case pour changer,", 12.0, gris(100));
        t.texte(170.0, 246.0, "clic droit pour la vider.", 12.0, gris(100));
        t.texte(170.0, 290.0, "Qui a le poisson ?", 18.0, rgb(40, 120, 200));
        for (i, ind) in self.indices.iter().enumerate() {
            t.texte_g(345.0, 18.0 + i as f32 * 22.0, &format!("{}. {}", i + 1, texte_indice(ind)), 11.5, gris(30));
        }
        if self.gagne {
            let m = maison_de(&self.sol, 3, 2);
            bravo(t, &format!("Bravo ! {} a le poisson. Clique pour une autre énigme", ATTRIBUTS[1].1[self.sol[1][m] as usize]));
        }
    }
    fn score(&self) -> i64 {
        self.resolus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Tubes de couleurs ----------------

const COUL_TUBES: [Color32; 9] = [
    Color32::from_rgb(230, 60, 70),
    Color32::from_rgb(250, 200, 40),
    Color32::from_rgb(70, 190, 90),
    Color32::from_rgb(60, 120, 230),
    Color32::from_rgb(170, 90, 220),
    Color32::from_rgb(250, 140, 40),
    Color32::from_rgb(60, 210, 210),
    Color32::from_rgb(250, 130, 190),
    Color32::from_rgb(130, 90, 60),
];

pub struct Tubes {
    tubes: Vec<Vec<u8>>,
    depart: Vec<Vec<u8>>,
    historique: Vec<Vec<Vec<u8>>>,
    choisi: Option<usize>,
    niveau: usize,
    gagne: bool,
}

impl Tubes {
    pub fn new() -> Self {
        let mut t = Tubes { tubes: vec![], depart: vec![], historique: vec![], choisi: None, niveau: 1, gagne: false };
        t.generer();
        t
    }
    fn generer(&mut self) {
        let n = (3 + self.niveau).min(9);
        let mut tout: Vec<u8> = (0..n as u8).flat_map(|c| [c; 4]).collect();
        for i in (1..tout.len()).rev() {
            tout.swap(i, de(i + 1));
        }
        let mut tubes: Vec<Vec<u8>> = tout.chunks(4).map(|c| c.to_vec()).collect();
        tubes.push(vec![]);
        tubes.push(vec![]);
        self.depart = tubes.clone();
        self.tubes = tubes;
        self.historique.clear();
        self.choisi = None;
        self.gagne = false;
    }
    fn pos(&self, i: usize) -> (f32, f32) {
        let n = self.tubes.len();
        let par_ligne = if n > 7 { n.div_ceil(2) } else { n };
        let ligne = i / par_ligne;
        let col = i % par_ligne;
        let largeur = L / par_ligne as f32;
        (largeur * (col as f32 + 0.5), if n > 7 { 40.0 + ligne as f32 * 170.0 } else { 120.0 })
    }
}

impl Jeu for Tubes {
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
        if dans(s.x, s.y, 10.0, 360.0, 120.0, 32.0) {
            if let Some(h) = self.historique.pop() {
                self.tubes = h;
            }
            return;
        }
        if dans(s.x, s.y, 140.0, 360.0, 150.0, 32.0) {
            self.tubes = self.depart.clone();
            self.historique.clear();
            return;
        }
        let Some(i) = (0..self.tubes.len()).find(|&i| {
            let (x, y) = self.pos(i);
            dans(s.x, s.y, x - 22.0, y - 10.0, 44.0, 150.0)
        }) else {
            self.choisi = None;
            return;
        };
        match self.choisi {
            None => {
                if !self.tubes[i].is_empty() {
                    self.choisi = Some(i);
                }
            }
            Some(a) => {
                self.choisi = None;
                if a == i {
                    return;
                }
                let Some(&c) = self.tubes[a].last() else { return };
                if self.tubes[i].len() >= 4 || self.tubes[i].last().is_some_and(|&d| d != c) {
                    return;
                }
                self.historique.push(self.tubes.clone());
                while self.tubes[a].last() == Some(&c) && self.tubes[i].len() < 4 {
                    self.tubes[a].pop();
                    self.tubes[i].push(c);
                }
                if self.tubes.iter().all(|t| t.is_empty() || (t.len() == 4 && t.iter().all(|x| *x == t[0]))) {
                    self.gagne = true;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(28, 30, 44));
        for (i, tube) in self.tubes.iter().enumerate() {
            let (x, mut y) = self.pos(i);
            if self.choisi == Some(i) {
                y -= 18.0;
            }
            t.rect_rond(x - 18.0, y, 36.0, 140.0, 14.0, Color32::from_white_alpha(25));
            for (k, &c) in tube.iter().enumerate() {
                let yy = y + 140.0 - (k + 1) as f32 * 32.0 - 4.0;
                t.rect_rond(x - 15.0, yy, 30.0, 32.0, if k == 0 { 12.0 } else { 2.0 }, COUL_TUBES[c as usize]);
            }
            t.cadre(x - 18.0, y, 36.0, 140.0, 2.0, gris(200));
        }
        t.rect_rond(10.0, 360.0, 120.0, 32.0, 6.0, rgb(80, 90, 120));
        t.texte(70.0, 376.0, "↩ Annuler", 15.0, Color32::WHITE);
        t.rect_rond(140.0, 360.0, 150.0, 32.0, 6.0, rgb(80, 90, 120));
        t.texte(215.0, 376.0, "↺ Recommencer", 15.0, Color32::WHITE);
        t.texte(480.0, 376.0, &format!("Niveau {}", self.niveau), 16.0, Color32::WHITE);
        if self.gagne {
            bravo(t, "Tout est trié ! Clique pour le niveau suivant");
        }
    }
    fn score(&self) -> i64 {
        self.niveau as i64 - 1 + self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}
