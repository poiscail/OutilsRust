//! Salle de gestion, jeux 4 : nettoyage d'océan, épicerie, ascenseurs, eau de la ville, cuisine moléculaire, salle
//! d'arcade, chirurgie pour rire, recyclage, fourmi reine, vignoble, base sous-marine, compagnie aérienne, volcan,
//! empire spatial.
use crate::arcade::*;
use crate::casse1::bravo;
use crate::gestion1::{appui, bouton, euros};
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🌊 Nettoyage de l'océan", aide: "Flèches ou ZQSD pour piloter le bateau. Ramasse les déchets, évite les tortues, puis rentre au port vider le filet. Achète un plus grand filet ou un moteur.", creer: || Box::new(Ocean::new()) },
        Def { nom: "🛒 Épicerie de quartier", aide: "Commande chaque jour ce qu'il faut. Les produits frais se gâtent vite : pas trop, pas trop peu. Ouvre tard pour gagner plus.", creer: || Box::new(Epicerie::new()) },
        Def { nom: "🛗 Ascenseurs", aide: "Clique un ascenseur puis un étage pour l'y envoyer. Les gens montent et descendent tout seuls. Personne ne doit attendre trop longtemps !", creer: || Box::new(Ascenseurs::new()) },
        Def { nom: "🚰 Eau de la ville", aide: "Clique pour poser un tuyau (clic droit pour l'enlever). Relie le barrage à tous les quartiers. Agrandis le barrage avant l'été.", creer: || Box::new(EauVille::new()) },
        Def { nom: "🧪 Cuisine moléculaire", aide: "Lis la commande, choisis l'ingrédient, la technique et la température, puis envoie l'assiette.", creer: || Box::new(Moleculaire::new()) },
        Def { nom: "🕹 Salle d'arcade (gestion)", aide: "Achète des bornes, règle le prix de la partie et clique les bornes en panne pour les réparer.", creer: || Box::new(SalleArcade::new()) },
        Def { nom: "🩺 Chirurgie pour rire", aide: "Attrape un objet à la souris et sors-le par le haut sans toucher les bords, sinon le patient fait « Aïe ! ».", creer: || Box::new(Chirurgie::new()) },
        Def { nom: "♻ Centre de recyclage", aide: "Trie le déchet devant toi : 1 papier, 2 plastique, 3 verre, 4 métal (ou clique la bonne benne). Achète des machines avec les gains.", creer: || Box::new(Recyclage::new()) },
        Def { nom: "🐜 Fourmi reine", aide: "Répartis tes fourmis entre nourrices, ouvrières et soldates. Creuse des salles pour grandir. Protège la colonie des araignées.", creer: || Box::new(FourmiReine::new()) },
        Def { nom: "🍇 Vignoble", aide: "Taille en hiver, traite au printemps, et choisis bien le jour des vendanges : trop tôt c'est acide, trop tard ça pourrit.", creer: || Box::new(Vignoble::new()) },
        Def { nom: "🌊 Base sous-marine", aide: "Construis des modules (oxygène, énergie, ferme, couchettes). Clique les fuites pour les réparer avant que l'eau n'entre.", creer: || Box::new(BaseMarine::new()) },
        Def { nom: "✈ Compagnie aérienne", aide: "Clique deux villes pour ouvrir une ligne (un avion par ligne). Le prix du kérosène change chaque mois.", creer: || Box::new(Aerienne::new()) },
        Def { nom: "🌋 Volcan", aide: "La lave descend la pente. Clique pour construire un mur (il coûte des pierres) et protéger les maisons.", creer: || Box::new(Volcan::new()) },
        Def { nom: "🪐 Empire spatial", aide: "Clique une de tes planètes (bleues) puis une cible pour y envoyer la moitié de tes vaisseaux. « Fin du tour » pour produire et avancer.", creer: || Box::new(Empire::new()) },
    ]
}

// ---------------- Nettoyage de l'océan ----------------

pub struct Ocean {
    x: f32,
    y: f32,
    cap: f32,
    dechets: Vec<(f32, f32, u8)>,
    tortues: Vec<(f32, f32, f32)>,
    filet: u32,
    capacite: u32,
    vitesse: f32,
    argent: f32,
    total: i64,
    message: String,
    choc: f32,
}

const DECHETS_OCEAN: [&str; 4] = ["🧴", "🥫", "👟", "🛍"];

impl Ocean {
    pub fn new() -> Self {
        let mut o = Ocean { x: 60.0, y: 340.0, cap: -0.6, dechets: vec![], tortues: vec![], filet: 0, capacite: 10, vitesse: 90.0, argent: 0.0, total: 0, message: "Ramasse les déchets !".into(), choc: 0.0 };
        for _ in 0..25 {
            o.dechets.push((entre(140.0, 620.0), entre(40.0, 380.0), de(4) as u8));
        }
        for _ in 0..3 {
            o.tortues.push((entre(200.0, 600.0), entre(60.0, 360.0), entre(0.0, 6.0)));
        }
        o
    }
}

impl Jeu for Ocean {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let m = e.solo;
        self.cap += m.ax() * dt * 2.5;
        let v = if m.h { self.vitesse } else if m.b { -self.vitesse * 0.4 } else { 0.0 };
        self.x = (self.x + self.cap.cos() * v * dt).clamp(10.0, 630.0);
        self.y = (self.y + self.cap.sin() * v * dt).clamp(30.0, 390.0);
        self.choc = (self.choc - dt).max(0.0);
        for d in &mut self.dechets {
            d.0 -= dt * 4.0;
            d.1 += (d.0 * 0.05).sin() * dt * 3.0;
        }
        self.dechets.retain(|d| d.0 > 100.0);
        if rnd() < dt * 1.2 && self.dechets.len() < 40 {
            self.dechets.push((640.0, entre(40.0, 380.0), de(4) as u8));
        }
        let (bx, by) = (self.x, self.y);
        let mut pris = 0;
        if self.filet < self.capacite {
            let place = self.capacite - self.filet;
            self.dechets.retain(|d| {
                if pris < place && dist((d.0, d.1), (bx, by)) < 18.0 {
                    pris += 1;
                    false
                } else {
                    true
                }
            });
        }
        self.filet += pris;
        for t in &mut self.tortues {
            t.2 += dt * 0.5;
            t.0 += t.2.cos() * 15.0 * dt;
            t.1 += t.2.sin() * 15.0 * dt;
            t.0 = t.0.clamp(130.0, 630.0);
            t.1 = t.1.clamp(40.0, 380.0);
            if dist((t.0, t.1), (bx, by)) < 20.0 && self.choc == 0.0 {
                self.choc = 2.0;
                self.argent -= 20.0;
                self.message = "Attention aux tortues ! -20 €".into();
            }
        }
        if self.x < 100.0 && self.y > 300.0 && self.filet > 0 {
            self.argent += self.filet as f32 * 5.0;
            self.total += self.filet as i64;
            self.message = format!("{} déchets déposés au port, +{}", self.filet, euros(self.filet as f32 * 5.0));
            self.filet = 0;
        }
        if appui(e, 380.0, 4.0, 120.0, 24.0) && self.argent >= 150.0 {
            self.argent -= 150.0;
            self.capacite += 5;
        }
        if appui(e, 506.0, 4.0, 128.0, 24.0) && self.argent >= 200.0 {
            self.argent -= 200.0;
            self.vitesse += 20.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 110, 170));
        t.rect(0.0, 290.0, 100.0, 110.0, rgb(200, 180, 130));
        t.rect(60.0, 310.0, 40.0, 10.0, rgb(120, 80, 50));
        t.texte(40.0, 300.0, "Port", 12.0, gris(40));
        for d in &self.dechets {
            t.texte(d.0, d.1, DECHETS_OCEAN[d.2 as usize], 16.0, Color32::WHITE);
        }
        for tt in &self.tortues {
            t.rond(tt.0, tt.1, 10.0, rgb(60, 150, 80));
            t.rond(tt.0 + tt.2.cos() * 12.0, tt.1 + tt.2.sin() * 12.0, 4.0, rgb(90, 170, 100));
        }
        let (c, s) = (self.cap.cos(), self.cap.sin());
        let pts = [(18.0, 0.0), (-12.0, -9.0), (-12.0, 9.0)].map(|(a, b): (f32, f32)| (self.x + a * c - b * s, self.y + a * s + b * c));
        t.poly(&pts, if self.choc > 0.0 { rgb(250, 120, 100) } else { rgb(250, 250, 240) });
        t.rect(0.0, 0.0, L, 32.0, Color32::from_black_alpha(120));
        t.texte_g(8.0, 16.0, &format!("Filet {}/{} · {} · {} ramassés", self.filet, self.capacite, euros(self.argent), self.total), 13.0, Color32::WHITE);
        bouton(t, 380.0, 4.0, 120.0, 24.0, "Filet +5 (150 €)", self.argent >= 150.0);
        bouton(t, 506.0, 4.0, 128.0, 24.0, "Moteur + (200 €)", self.argent >= 200.0);
        t.texte_g(8.0, 388.0, &self.message, 11.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Épicerie de quartier ----------------

const PRODUITS: [(&str, &str, f32, f32, u32); 8] = [
    // nom, dessin, coût, prix, jours avant de se gâter (0 = jamais)
    ("Pain", "🥖", 0.4, 1.2, 1),
    ("Lait", "🥛", 0.6, 1.3, 5),
    ("Pommes", "🍎", 0.3, 0.8, 7),
    ("Salades", "🥬", 0.5, 1.5, 3),
    ("Pâtes", "🍝", 0.6, 1.5, 0),
    ("Conserves", "🥫", 0.8, 2.0, 0),
    ("Fromage", "🧀", 2.0, 4.5, 10),
    ("Bonbons", "🍬", 0.5, 1.8, 0),
];

pub struct Epicerie {
    stock: Vec<Vec<u32>>, // pour chaque produit : l'âge de chaque article
    commande: [u32; 8],
    tard: bool,
    argent: f32,
    jour: u32,
    message: String,
    jetes: u32,
    ventes: i64,
}

impl Epicerie {
    pub fn new() -> Self {
        Epicerie { stock: vec![vec![0; 10]; 8], commande: [20, 10, 10, 8, 5, 5, 3, 5], tard: false, argent: 300.0, jour: 1, message: "Règle ta commande, puis « Ouvrir la journée ».".into(), jetes: 0, ventes: 0 }
    }
}

impl Jeu for Epicerie {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        for k in 0..8 {
            let y = 40.0 + k as f32 * 38.0;
            if appui(e, 360.0, y, 30.0, 30.0) && self.commande[k] > 0 {
                self.commande[k] -= if self.commande[k] >= 5 { 5 } else { self.commande[k] };
            }
            if appui(e, 440.0, y, 30.0, 30.0) {
                self.commande[k] += 5;
            }
        }
        if appui(e, 490.0, 40.0, 140.0, 40.0) {
            self.tard = !self.tard;
        }
        if appui(e, 490.0, 330.0, 140.0, 50.0) {
            let weekend = self.jour % 7 >= 5;
            let mut cout = 0.0;
            let mut recette = 0.0;
            let mut jete = 0;
            for k in 0..8 {
                let (_, _, achat, prix, garde) = PRODUITS[k];
                cout += self.commande[k] as f32 * achat;
                self.stock[k].extend(std::iter::repeat_n(0, self.commande[k] as usize));
                let base = [25.0, 12.0, 10.0, 8.0, 6.0, 5.0, 3.0, 6.0][k];
                let envie = base * entre(0.6, 1.4) * if weekend { 1.4 } else { 1.0 } * if self.tard { 1.3 } else { 1.0 };
                let vendus = (envie as usize).min(self.stock[k].len());
                // on vend d'abord les plus vieux
                self.stock[k].sort_unstable_by(|a, b| b.cmp(a));
                self.stock[k].drain(..vendus);
                recette += vendus as f32 * prix;
                self.ventes += vendus as i64;
                for a in &mut self.stock[k] {
                    *a += 1;
                }
                if garde > 0 {
                    let avant = self.stock[k].len();
                    self.stock[k].retain(|a| *a < garde);
                    jete += avant - self.stock[k].len();
                }
            }
            let frais = 40.0 + if self.tard { 25.0 } else { 0.0 };
            self.argent += recette - cout - frais;
            self.jetes += jete as u32;
            self.message = format!("Jour {} : ventes {}, achats {}, frais {}, {} produits jetés", self.jour, euros(recette), euros(cout), euros(frais), jete);
            self.jour += 1;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 235, 215));
        let jour = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"][((self.jour - 1) % 7) as usize];
        t.texte_g(10.0, 16.0, &format!("Jour {} ({jour}) · caisse {} · {} jetés", self.jour, euros(self.argent), self.jetes), 14.0, gris(30));
        for (k, &(n, d, achat, prix, garde)) in PRODUITS.iter().enumerate() {
            let y = 40.0 + k as f32 * 38.0;
            t.rect_rond(10.0, y, 340.0, 32.0, 5.0, Color32::from_white_alpha(160));
            t.texte_g(16.0, y + 16.0, &format!("{d} {n}"), 13.0, gris(30));
            t.texte_g(130.0, y + 16.0, &format!("en rayon {}", self.stock[k].len()), 11.0, gris(60));
            t.texte_g(215.0, y + 16.0, &format!("{:.2} → {:.2} €", achat, prix), 11.0, gris(60));
            t.texte_g(305.0, y + 16.0, &if garde > 0 { format!("{garde} j") } else { "∞".into() }, 11.0, if garde > 0 && garde <= 3 { rgb(200, 60, 40) } else { gris(60) });
            bouton(t, 360.0, y, 30.0, 30.0, "−", true);
            t.texte(415.0, y + 15.0, &self.commande[k].to_string(), 14.0, gris(20));
            bouton(t, 440.0, y, 30.0, 30.0, "+", true);
        }
        t.texte(415.0, 30.0, "commande", 10.0, gris(60));
        bouton(t, 490.0, 40.0, 140.0, 40.0, if self.tard { "🌙 Ouvert tard" } else { "Fermeture à 19 h" }, self.tard);
        bouton(t, 490.0, 330.0, 140.0, 50.0, "Ouvrir la journée ▶", true);
        t.texte_g(10.0, 380.0, &self.message, 11.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.argent as i64
    }
    fn fini(&self) -> bool {
        self.argent < -200.0
    }
}

// ---------------- Ascenseurs ----------------

const ETAGES: usize = 10;

struct Cabine {
    y: f32,
    cible: usize,
    dedans: Vec<(usize, f32)>,
    porte: f32,
}

pub struct Ascenseurs {
    cabines: Vec<Cabine>,
    attente: Vec<Vec<(usize, f32)>>,
    choisi: Option<usize>,
    livres: i64,
    faches: u32,
    temps: f32,
}

impl Ascenseurs {
    pub fn new() -> Self {
        Ascenseurs { cabines: (0..3).map(|_| Cabine { y: 0.0, cible: 0, dedans: vec![], porte: 0.0 }).collect(), attente: vec![vec![]; ETAGES], choisi: None, livres: 0, faches: 0, temps: 0.0 }
    }
    fn y_etage(n: usize) -> f32 {
        370.0 - n as f32 * 35.0
    }
}

impl Jeu for Ascenseurs {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        let rythme = 0.6 + self.temps / 120.0;
        if rnd() < dt * rythme {
            let de_ = if rnd() < 0.4 { 0 } else { de(ETAGES) };
            let mut vers = de(ETAGES);
            if vers == de_ {
                vers = (vers + 1 + de(ETAGES - 1)) % ETAGES;
            }
            self.attente[de_].push((vers, 0.0));
        }
        for et in &mut self.attente {
            for p in et.iter_mut() {
                p.1 += dt;
            }
            let avant = et.len();
            et.retain(|p| p.1 < 40.0);
            self.faches += (avant - et.len()) as u32;
        }
        for c in &mut self.cabines {
            let but = c.cible as f32;
            if c.porte > 0.0 {
                c.porte -= dt;
                continue;
            }
            if (c.y - but).abs() > 0.01 {
                c.y += (but - c.y).signum() * (dt * 1.5).min((but - c.y).abs());
                continue;
            }
            // arrivé : on décharge et on charge
            let n = c.cible;
            let avant = c.dedans.len();
            c.dedans.retain(|p| p.0 != n);
            let sortis = avant - c.dedans.len();
            self.livres += sortis as i64;
            let place = 8 - c.dedans.len();
            let combien = place.min(self.attente[n].len());
            let montent: Vec<(usize, f32)> = self.attente[n].drain(..combien).collect();
            if sortis > 0 || !montent.is_empty() {
                c.porte = 0.8;
            }
            c.dedans.extend(montent);
            // la cabine va d'elle-même vers la destination la plus proche de ses passagers
            if let Some(p) = c.dedans.iter().min_by_key(|p| (p.0 as i32 - n as i32).abs()) {
                c.cible = p.0;
            }
        }
        if e.clic {
            if let Some(s) = e.souris {
                for k in 0..self.cabines.len() {
                    let x = 200.0 + k as f32 * 70.0;
                    if s.x > x && s.x < x + 50.0 {
                        self.choisi = Some(k);
                    }
                }
                if s.x < 190.0 {
                    if let Some(k) = self.choisi {
                        let n = ((370.0 + 17.0 - s.y) / 35.0).floor();
                        if (0.0..ETAGES as f32).contains(&n) {
                            self.cabines[k].cible = n as usize;
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(200, 210, 225));
        for n in 0..ETAGES {
            let y = Self::y_etage(n);
            t.rect(10.0, y + 15.0, 420.0, 2.0, gris(120));
            t.texte_g(14.0, y, &if n == 0 { "RDC".to_string() } else { format!("{n}e") }, 11.0, gris(40));
            for (i, p) in self.attente[n].iter().enumerate().take(8) {
                let c = if p.1 > 30.0 { rgb(220, 50, 40) } else if p.1 > 18.0 { rgb(240, 160, 40) } else { rgb(60, 120, 200) };
                t.rond(60.0 + i as f32 * 16.0, y + 4.0, 6.0, c);
                t.texte(60.0 + i as f32 * 16.0, y + 4.0, &p.0.to_string(), 8.0, Color32::WHITE);
            }
        }
        for (k, c) in self.cabines.iter().enumerate() {
            let x = 200.0 + k as f32 * 70.0;
            t.rect(x, 25.0, 50.0, 360.0, gris(170));
            let y = 370.0 - c.y * 35.0 - 13.0;
            t.rect_rond(x + 2.0, y, 46.0, 30.0, 4.0, if self.choisi == Some(k) { rgb(250, 190, 60) } else { rgb(150, 160, 180) });
            t.texte(x + 25.0, y + 9.0, &format!("{} pers.", c.dedans.len()), 9.0, gris(20));
            t.texte(x + 25.0, y + 21.0, &format!("→ {}", c.cible), 10.0, gris(20));
        }
        t.texte_g(440.0, 30.0, &format!("{} personnes livrées", self.livres), 14.0, gris(30));
        t.texte_g(440.0, 55.0, &format!("{} sont parties fâchées", self.faches), 13.0, rgb(180, 50, 40));
        t.texte_g(440.0, 100.0, "1. Clique un ascenseur", 12.0, gris(50));
        t.texte_g(440.0, 120.0, "2. Clique un étage à gauche", 12.0, gris(50));
        t.texte_g(440.0, 150.0, "Le chiffre sur chaque personne", 11.0, gris(70));
        t.texte_g(440.0, 166.0, "est l'étage où elle veut aller.", 11.0, gris(70));
    }
    fn score(&self) -> i64 {
        self.livres
    }
    fn fini(&self) -> bool {
        self.faches >= 15
    }
}

// ---------------- Eau de la ville ----------------

const EW: usize = 20;
const EH: usize = 11;

pub struct EauVille {
    tuyaux: Vec<bool>,
    quartiers: Vec<(usize, u32)>,
    barrage: f32,
    taille: f32,
    argent: f32,
    jour: u32,
    minuterie: f32,
    servis: Vec<bool>,
    bons_jours: i64,
    message: String,
}

impl EauVille {
    pub fn new() -> Self {
        let mut q = vec![];
        while q.len() < 6 {
            let i = (2 + de(EH - 3)) * EW + 6 + de(EW - 7);
            if !q.iter().any(|&(j, _): &(usize, u32)| j == i) {
                q.push((i, 50 + de(100) as u32));
            }
        }
        EauVille { tuyaux: vec![false; EW * EH], quartiers: q, barrage: 60.0, taille: 100.0, argent: 600.0, jour: 80, minuterie: 2.0, servis: vec![false; 6], bons_jours: 0, message: "Relie le barrage (à gauche) aux quartiers".into() }
    }
    fn relies(&self) -> Vec<bool> {
        let mut vu = vec![false; EW * EH];
        let mut pile: Vec<usize> = (0..EH).map(|y| y * EW).filter(|&i| self.tuyaux[i]).collect();
        for &i in &pile {
            vu[i] = true;
        }
        while let Some(i) = pile.pop() {
            let (x, y) = (i % EW, i / EW);
            let mut v = vec![];
            if x > 0 {
                v.push(i - 1);
            }
            if x + 1 < EW {
                v.push(i + 1);
            }
            if y > 0 {
                v.push(i - EW);
            }
            if y + 1 < EH {
                v.push(i + EW);
            }
            for j in v {
                if self.tuyaux[j] && !vu[j] {
                    vu[j] = true;
                    pile.push(j);
                }
            }
        }
        self.quartiers.iter().map(|&(q, _)| {
            let (x, y) = (q % EW, q / EW);
            [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                nx >= 0 && ny >= 0 && (nx as usize) < EW && (ny as usize) < EH && vu[ny as usize * EW + nx as usize]
            })
        }).collect()
    }
}

impl Jeu for EauVille {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let c = 30.0;
        if let Some(s) = e.souris {
            if s.y > 40.0 && s.y < 40.0 + EH as f32 * c && s.x < EW as f32 * c {
                let i = ((s.y - 40.0) / c) as usize * EW + (s.x / c) as usize;
                let quartier = self.quartiers.iter().any(|&(q, _)| q == i);
                if (e.clic || e.tenu) && !self.tuyaux[i] && !quartier && self.argent >= 10.0 {
                    self.tuyaux[i] = true;
                    self.argent -= 10.0;
                }
                if e.clic_droit && self.tuyaux[i] {
                    self.tuyaux[i] = false;
                    self.argent += 5.0;
                }
            }
        }
        if appui(e, 470.0, 4.0, 164.0, 28.0) && self.argent >= 400.0 {
            self.argent -= 400.0;
            self.taille += 50.0;
        }
        self.minuterie -= dt;
        if self.minuterie > 0.0 {
            return;
        }
        self.minuterie = 2.0;
        self.jour = (self.jour + 1) % 360;
        let saison = (self.jour as f32 / 360.0 * std::f32::consts::TAU).cos(); // 1 en hiver, -1 en été
        let pluie = if rnd() < 0.3 + saison * 0.2 { entre(5.0, 25.0) } else { 0.0 };
        self.barrage = (self.barrage + pluie).min(self.taille);
        self.servis = self.relies();
        let mut besoin = 0.0;
        for (k, &(_, habitants)) in self.quartiers.iter().enumerate() {
            if self.servis[k] {
                besoin += habitants as f32 * 0.04 * (1.3 - saison * 0.3);
            }
        }
        let fuites = self.tuyaux.iter().filter(|t| **t).count() as f32 * 0.01;
        if self.barrage >= besoin + fuites {
            self.barrage -= besoin + fuites;
            let n = self.servis.iter().filter(|s| **s).count();
            self.argent += besoin * 3.0;
            if n == self.quartiers.len() {
                self.bons_jours += 1;
            }
            self.message = format!("{n} quartiers sur {} ont de l'eau", self.quartiers.len());
        } else {
            self.barrage = 0.0;
            self.message = "⚠ Le barrage est vide : coupures d'eau !".into();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 170, 90));
        let c = 30.0;
        for y in 0..EH {
            t.rect(0.0, 40.0 + y as f32 * c, c, c, rgb(60, 120, 200));
        }
        for i in 0..EW * EH {
            if self.tuyaux[i] {
                let (x, y) = ((i % EW) as f32 * c, 40.0 + (i / EW) as f32 * c);
                t.rect(x + 9.0, y + 9.0, 12.0, 12.0, gris(170));
                for (dx, dy, ok) in [(1i32, 0i32, i % EW + 1 < EW), (0, 1, i / EW + 1 < EH)] {
                    let j = (i as i32 + dx + dy * EW as i32) as usize;
                    if ok && self.tuyaux[j] {
                        t.rect(x + 9.0 + dx as f32 * 12.0, y + 9.0 + dy as f32 * 12.0, 12.0, 12.0, gris(170));
                    }
                }
            }
        }
        for (k, &(q, h)) in self.quartiers.iter().enumerate() {
            let (x, y) = ((q % EW) as f32 * c, 40.0 + (q / EW) as f32 * c);
            t.rect_rond(x + 2.0, y + 2.0, c - 4.0, c - 4.0, 4.0, if self.servis.get(k) == Some(&true) { rgb(80, 160, 240) } else { rgb(200, 90, 70) });
            t.texte(x + c / 2.0, y + c / 2.0, "🏘", 16.0, Color32::WHITE);
            t.texte(x + c / 2.0, y + c + 4.0, &h.to_string(), 9.0, gris(20));
        }
        let saison = ["hiver", "printemps", "été", "automne"][((self.jour + 45) % 360 / 90) as usize];
        t.texte_g(8.0, 12.0, &format!("Jour {} ({saison}) · {} · tuyau 10 €", self.jour, euros(self.argent)), 13.0, gris(20));
        t.jauge(8.0, 24.0, 200.0, 10.0, self.barrage / self.taille, rgb(60, 120, 230));
        t.texte_g(214.0, 29.0, &format!("barrage {:.0}/{:.0}", self.barrage, self.taille), 11.0, gris(20));
        bouton(t, 470.0, 4.0, 164.0, 28.0, "Agrandir le barrage 400 €", self.argent >= 400.0);
        t.texte_g(8.0, 390.0, &format!("{} · {} jours où tout le monde a eu de l'eau", self.message, self.bons_jours), 11.0, gris(20));
    }
    fn score(&self) -> i64 {
        self.bons_jours
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Cuisine moléculaire ----------------

const INGREDIENTS_M: [&str; 6] = ["🥭 Mangue", "🍓 Fraise", "🥕 Carotte", "🫒 Olive", "🍫 Chocolat", "🍋 Citron"];
const TECHNIQUES: [(&str, &str); 5] = [("Sphérification", "perles"), ("Gélification", "spaghettis"), ("Émulsion", "mousse"), ("Azote liquide", "glace"), ("Fumée", "nuage")];
const TEMPERATURES: [&str; 3] = ["❄ froid", "🌡 tiède", "🔥 chaud"];
// température qui réussit chaque technique
const BONNE_TEMP: [usize; 5] = [0, 2, 1, 0, 1];

pub struct Moleculaire {
    commande: (usize, usize),
    ingredient: Option<usize>,
    technique: Option<usize>,
    temp: Option<usize>,
    points: i64,
    rates: u32,
    temps: f32,
    message: String,
}

impl Moleculaire {
    pub fn new() -> Self {
        Moleculaire { commande: (de(6), de(5)), ingredient: None, technique: None, temp: None, points: 0, rates: 0, temps: 45.0, message: "Chaque technique a sa bonne température : à toi de trouver !".into() }
    }
}

impl Jeu for Moleculaire {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        for k in 0..6 {
            if appui(e, 20.0 + (k % 3) as f32 * 120.0, 130.0 + (k / 3) as f32 * 44.0, 114.0, 38.0) {
                self.ingredient = Some(k);
            }
        }
        for k in 0..5 {
            if appui(e, 20.0 + k as f32 * 122.0, 240.0, 116.0, 38.0) {
                self.technique = Some(k);
            }
        }
        for k in 0..3 {
            if appui(e, 20.0 + k as f32 * 122.0, 300.0, 116.0, 38.0) {
                self.temp = Some(k);
            }
        }
        if appui(e, 420.0, 300.0, 200.0, 40.0) {
            if let (Some(i), Some(tc), Some(tp)) = (self.ingredient, self.technique, self.temp) {
                let bon = (i, tc) == self.commande;
                let cuit = BONNE_TEMP[tc] == tp;
                if bon && cuit {
                    self.points += 10 + self.temps.max(0.0) as i64;
                    self.message = "👨‍🍳 Le client est ravi !".into();
                } else if bon {
                    self.points += 3;
                    self.message = format!("Bonne idée, mais la {} se rate à cette température", TECHNIQUES[tc].0.to_lowercase());
                } else {
                    self.rates += 1;
                    self.message = "Ce n'est pas ce qui était commandé…".into();
                }
                self.commande = (de(6), de(5));
                self.temps = 45.0;
                self.ingredient = None;
                self.technique = None;
                self.temp = None;
            }
        }
        if self.temps <= 0.0 {
            self.rates += 1;
            self.message = "Trop lent, le client est parti".into();
            self.commande = (de(6), de(5));
            self.temps = 45.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 35, 45));
        let (i, tc) = self.commande;
        let nom = INGREDIENTS_M[i].split_once(' ').map_or("", |p| p.1).to_lowercase();
        t.rect_rond(20.0, 20.0, 600.0, 80.0, 10.0, rgb(250, 245, 230));
        t.texte(320.0, 45.0, &format!("Commande : {} de {}", TECHNIQUES[tc].1, nom), 18.0, gris(30));
        t.jauge(120.0, 72.0, 400.0, 10.0, self.temps / 45.0, rgb(240, 150, 60));
        for (k, n) in INGREDIENTS_M.iter().enumerate() {
            bouton(t, 20.0 + (k % 3) as f32 * 120.0, 130.0 + (k / 3) as f32 * 44.0, 114.0, 38.0, n, self.ingredient == Some(k));
        }
        for (k, (n, _)) in TECHNIQUES.iter().enumerate() {
            bouton(t, 20.0 + k as f32 * 122.0, 240.0, 116.0, 38.0, n, self.technique == Some(k));
        }
        for (k, n) in TEMPERATURES.iter().enumerate() {
            bouton(t, 20.0 + k as f32 * 122.0, 300.0, 116.0, 38.0, n, self.temp == Some(k));
        }
        let pret = self.ingredient.is_some() && self.technique.is_some() && self.temp.is_some();
        bouton(t, 420.0, 300.0, 200.0, 40.0, "🍽 Envoyer l'assiette", pret);
        // l'assiette
        t.rond(510.0, 170.0, 50.0, gris(240));
        t.cercle(510.0, 170.0, 38.0, 1.0, gris(200));
        if let (Some(k), Some(tc)) = (self.ingredient, self.technique) {
            let col = [rgb(250, 180, 40), rgb(230, 50, 70), rgb(240, 130, 40), rgb(110, 130, 40), rgb(90, 50, 30), rgb(240, 230, 80)][k];
            match tc {
                0 => (0..7).for_each(|n| t.rond(490.0 + (n % 4) as f32 * 12.0, 162.0 + (n / 4) as f32 * 14.0, 5.0, col)),
                1 => (0..4).for_each(|n| t.trait_(480.0, 155.0 + n as f32 * 9.0, 540.0, 160.0 + n as f32 * 8.0, 3.0, col)),
                2 => t.rond(510.0, 170.0, 24.0, col.gamma_multiply(0.7)),
                3 => t.rond(510.0, 168.0, 16.0, col),
                _ => (0..5).for_each(|n| t.rond(495.0 + n as f32 * 8.0, 160.0 - (n % 2) as f32 * 8.0, 10.0, Color32::from_white_alpha(120))),
            }
        }
        t.texte_g(20.0, 360.0, &format!("{} points · {} plats ratés (6 = fin)", self.points, self.rates), 13.0, Color32::WHITE);
        t.texte_g(20.0, 382.0, &self.message, 12.0, rgb(255, 220, 140));
    }
    fn score(&self) -> i64 {
        self.points
    }
    fn fini(&self) -> bool {
        self.rates >= 6
    }
}

// ---------------- Salle d'arcade (gestion) ----------------

const BORNES: [(&str, f32, f32); 5] = [("Course", 800.0, 1.0), ("Tir", 1000.0, 1.2), ("Danse", 1500.0, 1.5), ("Flipper", 1200.0, 1.3), ("Pince à peluches", 600.0, 0.9)];

struct Borne {
    sorte: usize,
    panne: bool,
    joueur: f32,
}

pub struct SalleArcade {
    bornes: Vec<Borne>,
    prix: f32,
    argent: f32,
    gens: Vec<(f32, f32, f32, f32, bool)>,
    parties: i64,
    heure: f32,
    message: String,
}

impl SalleArcade {
    pub fn new() -> Self {
        SalleArcade { bornes: vec![Borne { sorte: 0, panne: false, joueur: 0.0 }, Borne { sorte: 4, panne: false, joueur: 0.0 }], prix: 1.0, argent: 1000.0, gens: vec![], parties: 0, heure: 14.0, message: "Bienvenue dans ta salle d'arcade !".into() }
    }
    fn pos(i: usize) -> (f32, f32) {
        (30.0 + (i % 6) as f32 * 70.0, 70.0 + (i / 6) as f32 * 110.0)
    }
}

impl Jeu for SalleArcade {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.heure += dt / 10.0;
        if self.heure >= 24.0 {
            self.heure = 14.0;
            self.argent -= 50.0 + self.bornes.len() as f32 * 10.0;
            self.message = "Nouvelle journée (loyer et électricité payés)".into();
        }
        let attrait: f32 = self.bornes.iter().filter(|b| !b.panne).map(|b| BORNES[b.sorte].2).sum();
        let soir = if self.heure > 17.0 && self.heure < 21.0 { 1.8 } else { 1.0 };
        if rnd() < dt * attrait * 0.25 * soir * (2.0 / (self.prix + 1.0)).min(1.5) && self.gens.len() < 20 {
            self.gens.push((320.0, 390.0, -1.0, 0.0, false));
        }
        for b in &mut self.bornes {
            if b.joueur > 0.0 {
                b.joueur -= dt;
                if rnd() < dt * 0.008 {
                    b.panne = true;
                    b.joueur = 0.0;
                }
            }
        }
        // chaque visiteur : (x, y, borne visée ou -1, attente / temps de jeu restant, en train de jouer)
        let mut payes = 0;
        for g in &mut self.gens {
            if g.2 < 0.0 {
                let libres: Vec<usize> = self.bornes.iter().enumerate().filter(|(_, b)| !b.panne && b.joueur <= 0.0).map(|(i, _)| i).collect();
                if libres.is_empty() {
                    g.3 += dt;
                    g.1 = (g.1 - dt * 20.0).max(320.0);
                } else {
                    let i = libres[de(libres.len())];
                    g.2 = i as f32;
                    g.3 = 0.0;
                    self.bornes[i].joueur = 99.0;
                }
                continue;
            }
            let i = g.2 as usize;
            if i >= self.bornes.len() || self.bornes[i].panne {
                g.3 = 99.0; // la borne est tombée en panne : le visiteur s'en va
                continue;
            }
            let (tx, ty) = Self::pos(i);
            let (tx, ty) = (tx + 25.0, ty + 78.0);
            let d = dist((g.0, g.1), (tx, ty));
            if !g.4 {
                if d > 3.0 {
                    g.0 += (tx - g.0) / d * dt * 90.0;
                    g.1 += (ty - g.1) / d * dt * 90.0;
                } else {
                    g.4 = true;
                    g.3 = entre(4.0, 8.0);
                    payes += 1;
                    self.bornes[i].joueur = g.3;
                }
            } else {
                g.3 -= dt;
            }
        }
        self.argent += payes as f32 * self.prix;
        self.parties += payes;
        self.gens.retain(|g| !(g.4 && g.3 <= 0.0) && g.3 < 15.0 && !(g.2 >= 0.0 && !g.4 && g.3 >= 99.0));
        if e.clic {
            if let Some(s) = e.souris {
                for (i, b) in self.bornes.iter_mut().enumerate() {
                    let (x, y) = Self::pos(i);
                    if b.panne && dans(s.x, s.y, x, y, 50.0, 70.0) && self.argent >= 30.0 {
                        b.panne = false;
                        self.argent -= 30.0;
                        self.message = "Borne réparée (30 €)".into();
                    }
                }
            }
        }
        for k in 0..5 {
            if appui(e, 460.0, 40.0 + k as f32 * 40.0, 170.0, 34.0) && self.argent >= BORNES[k].1 && self.bornes.len() < 18 {
                self.argent -= BORNES[k].1;
                self.bornes.push(Borne { sorte: k, panne: false, joueur: 0.0 });
            }
        }
        if appui(e, 460.0, 250.0, 40.0, 30.0) {
            self.prix = (self.prix - 0.5).max(0.5);
        }
        if appui(e, 590.0, 250.0, 40.0, 30.0) {
            self.prix += 0.5;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(25, 15, 40));
        for (i, b) in self.bornes.iter().enumerate() {
            let (x, y) = Self::pos(i);
            let c = [rgb(230, 60, 60), rgb(60, 180, 90), rgb(220, 80, 200), rgb(60, 140, 230), rgb(240, 190, 50)][b.sorte];
            t.rect_rond(x, y, 50.0, 70.0, 5.0, if b.panne { gris(70) } else { c });
            t.rect(x + 7.0, y + 8.0, 36.0, 26.0, if b.panne { gris(30) } else { rgb(20, 30, 60) });
            if b.joueur > 0.0 && !b.panne {
                t.rond(x + 15.0 + (b.joueur * 3.0).sin() * 8.0, y + 21.0, 4.0, rgb(255, 255, 140));
            }
            t.texte(x + 25.0, y + 52.0, BORNES[b.sorte].0.split(' ').next().unwrap_or(""), 9.0, Color32::WHITE);
            if b.panne {
                t.texte(x + 25.0, y + 21.0, "🔧", 16.0, rgb(255, 200, 80));
            }
        }
        for g in &self.gens {
            t.rond(g.0, g.1, 6.0, rgb(250, 210, 170));
        }
        t.texte_g(10.0, 16.0, &format!("{:02}h · {} · {} parties jouées", self.heure as u32, euros(self.argent), self.parties), 14.0, Color32::WHITE);
        for (k, &(n, prix, _)) in BORNES.iter().enumerate() {
            bouton(t, 460.0, 40.0 + k as f32 * 40.0, 170.0, 34.0, &format!("{n} {}", euros(prix)), self.argent >= prix);
        }
        bouton(t, 460.0, 250.0, 40.0, 30.0, "−", true);
        t.texte(545.0, 265.0, &format!("partie {:.2} €", self.prix), 12.0, Color32::WHITE);
        bouton(t, 590.0, 250.0, 40.0, 30.0, "+", true);
        t.texte_g(460.0, 300.0, "Clique une borne en panne", 11.0, gris(200));
        t.texte_g(460.0, 316.0, "pour la réparer (30 €).", 11.0, gris(200));
        t.texte_g(10.0, 388.0, &self.message, 11.0, gris(220));
    }
    fn score(&self) -> i64 {
        self.parties
    }
    fn fini(&self) -> bool {
        self.argent < -300.0
    }
}

// ---------------- Chirurgie pour rire ----------------

const OBJETS_DROLES: [&str; 8] = ["🦆", "🔑", "🎲", "🍌", "⏰", "🧦", "🐟", "🎈"];

pub struct Chirurgie {
    trous: Vec<(f32, f32, f32, usize, bool)>,
    tenu: Option<usize>,
    pos: (f32, f32),
    aie: u32,
    flash: f32,
    patients: i64,
}

impl Chirurgie {
    pub fn new() -> Self {
        let mut c = Chirurgie { trous: vec![], tenu: None, pos: (0.0, 0.0), aie: 0, flash: 0.0, patients: 0 };
        c.nouveau();
        c
    }
    fn nouveau(&mut self) {
        let places = [(220.0, 200.0), (320.0, 260.0), (420.0, 200.0), (270.0, 320.0), (380.0, 320.0)];
        let marge = (self.patients as f32 * 1.5).min(8.0);
        self.trous = places.iter().map(|&(x, y)| (x, y, 26.0 - marge, de(8), true)).collect();
    }
    /// Le couloir sûr : le trou de départ et le chemin tout droit vers le haut.
    fn sur(&self, k: usize, p: (f32, f32)) -> bool {
        let (x, y, r, ..) = self.trous[k];
        dist(p, (x, y)) < r || ((p.0 - x).abs() < r * 0.55 && p.1 < y)
    }
}

impl Jeu for Chirurgie {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.flash = (self.flash - dt).max(0.0);
        let Some(s) = e.souris else { return };
        let p = (s.x, s.y);
        if e.clic && self.tenu.is_none() {
            self.tenu = self.trous.iter().position(|t| t.4 && dist(p, (t.0, t.1)) < t.2);
        }
        if let Some(k) = self.tenu {
            self.pos = p;
            if !self.sur(k, p) && self.flash == 0.0 {
                self.aie += 1;
                self.flash = 0.8;
                self.tenu = None;
            } else if p.1 < 70.0 {
                self.trous[k].4 = false;
                self.tenu = None;
                if self.trous.iter().all(|t| !t.4) {
                    self.patients += 1;
                    self.nouveau();
                }
            } else if e.lache {
                self.tenu = None;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(if self.flash > 0.0 { rgb(200, 60, 60) } else { rgb(140, 200, 190) });
        t.rect(0.0, 0.0, L, 70.0, rgb(230, 240, 240));
        t.texte(320.0, 35.0, "↑ Sors les objets par ici ↑", 16.0, gris(80));
        t.rect_rond(150.0, 130.0, 340.0, 250.0, 80.0, rgb(250, 210, 180));
        t.rond(320.0, 110.0, 50.0, rgb(250, 210, 180));
        t.rond(305.0, 100.0, 5.0, gris(30));
        t.rond(335.0, 100.0, 5.0, gris(30));
        if self.flash > 0.0 {
            t.texte(320.0, 128.0, "😫 AÏE !", 18.0, rgb(200, 30, 30));
        } else {
            t.trait_(305.0, 125.0, 335.0, 125.0, 3.0, gris(30));
        }
        for (k, &(x, y, r, o, la)) in self.trous.iter().enumerate() {
            t.rond(x, y, r, rgb(150, 60, 60));
            if la && self.tenu != Some(k) {
                t.texte(x, y, OBJETS_DROLES[o], r * 0.9, Color32::WHITE);
            }
        }
        if let Some(k) = self.tenu {
            let (x, y, r, o, _) = self.trous[k];
            t.rect(x - r * 0.55, 70.0, r * 1.1, y - 70.0, Color32::from_white_alpha(40));
            t.texte(self.pos.0, self.pos.1, OBJETS_DROLES[o], r * 0.9, Color32::WHITE);
        }
        t.texte_g(10.0, 388.0, &format!("{} patients guéris · {} « Aïe ! » (5 = fin)", self.patients, self.aie), 13.0, gris(20));
    }
    fn score(&self) -> i64 {
        self.patients * 10 + self.trous.iter().filter(|t| !t.4).count() as i64
    }
    fn fini(&self) -> bool {
        self.aie >= 5
    }
}

// ---------------- Centre de recyclage ----------------

const BENNES: [(&str, Color32); 4] = [("Papier", Color32::from_rgb(60, 120, 220)), ("Plastique", Color32::from_rgb(240, 200, 40)), ("Verre", Color32::from_rgb(60, 170, 80)), ("Métal", Color32::from_rgb(150, 150, 160))];
const DECHETS_TRI: [(&str, usize); 12] = [("📰", 0), ("📦", 0), ("✉", 0), ("🧴", 1), ("🥤", 1), ("🛍", 1), ("🍾", 2), ("🫙", 2), ("🍷", 2), ("🥫", 3), ("🔩", 3), ("🔧", 3)];

pub struct Recyclage {
    tapis: Vec<(f32, usize)>,
    vitesse: f32,
    argent: f32,
    tries: i64,
    erreurs: u32,
    trieuses: u32,
    prochain: f32,
    message: String,
}

impl Recyclage {
    pub fn new() -> Self {
        Recyclage { tapis: vec![], vitesse: 50.0, argent: 0.0, tries: 0, erreurs: 0, trieuses: 0, prochain: 0.0, message: "Trie avant que le déchet tombe au bout du tapis".into() }
    }
    fn trier(&mut self, benne: usize) {
        if let Some(i) = self.tapis.iter().position(|d| d.0 > 250.0) {
            let (_, d) = self.tapis.remove(i);
            if DECHETS_TRI[d].1 == benne {
                self.tries += 1;
                self.argent += 2.0;
                self.vitesse += 0.6;
            } else {
                self.erreurs += 1;
                self.message = format!("Oups : ça allait dans la benne {}", BENNES[DECHETS_TRI[d].1].0.to_lowercase());
            }
        }
    }
}

impl Jeu for Recyclage {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.prochain -= dt;
        if self.prochain <= 0.0 {
            self.tapis.push((0.0, de(12)));
            self.prochain = 70.0 / self.vitesse;
        }
        for d in &mut self.tapis {
            d.0 += self.vitesse * dt;
        }
        // les machines trient toutes seules une partie des déchets
        if self.trieuses > 0 && rnd() < dt * self.trieuses as f32 * 0.3 {
            if let Some(i) = self.tapis.iter().position(|d| d.0 > 120.0 && d.0 < 250.0) {
                self.tapis.remove(i);
                self.tries += 1;
                self.argent += 1.0;
            }
        }
        let avant = self.tapis.len();
        self.tapis.retain(|d| d.0 < 420.0);
        if self.tapis.len() < avant {
            self.erreurs += (avant - self.tapis.len()) as u32;
            self.message = "Un déchet est parti à la décharge !".into();
        }
        if let Some(c) = e.chiffre() {
            if (1..=4).contains(&c) {
                self.trier(c as usize - 1);
            }
        }
        for k in 0..4 {
            if appui(e, 20.0 + k as f32 * 150.0, 250.0, 140.0, 100.0) {
                self.trier(k);
            }
        }
        if appui(e, 480.0, 4.0, 150.0, 26.0) && self.argent >= 60.0 {
            self.argent -= 60.0;
            self.trieuses += 1;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(220, 225, 220));
        t.rect(0.0, 120.0, 440.0, 50.0, gris(70));
        for k in 0..12 {
            t.rect(((k as f32 * 40.0) + self.tries as f32 * 7.0) % 440.0, 140.0, 3.0, 10.0, gris(110));
        }
        t.rect(250.0, 110.0, 70.0, 70.0, Color32::from_rgba_unmultiplied(255, 220, 60, 60));
        t.texte(285.0, 100.0, "trie ici", 11.0, gris(50));
        for &(x, d) in &self.tapis {
            t.texte(x, 140.0, DECHETS_TRI[d].0, 24.0, Color32::WHITE);
        }
        for k in 0..self.trieuses.min(8) {
            t.rect_rond(130.0 + k as f32 * 14.0, 90.0, 12.0, 24.0, 3.0, rgb(240, 140, 40));
        }
        for (k, &(n, c)) in BENNES.iter().enumerate() {
            let x = 20.0 + k as f32 * 150.0;
            t.rect_rond(x, 250.0, 140.0, 100.0, 8.0, c);
            t.texte(x + 70.0, 290.0, n, 16.0, Color32::WHITE);
            t.texte(x + 70.0, 320.0, &format!("touche {}", k + 1), 11.0, Color32::WHITE);
        }
        t.texte_g(10.0, 16.0, &format!("{} triés · {} erreurs (10 = fin) · {}", self.tries, self.erreurs, euros(self.argent)), 13.0, gris(30));
        bouton(t, 480.0, 4.0, 150.0, 26.0, &format!("Trieuse auto 60 € ({})", self.trieuses), self.argent >= 60.0);
        t.texte_g(10.0, 380.0, &self.message, 12.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.tries
    }
    fn fini(&self) -> bool {
        self.erreurs >= 10
    }
}

// ---------------- Fourmi reine ----------------

pub struct FourmiReine {
    fourmis: f32,
    oeufs: f32,
    nourriture: f32,
    salles: u32,
    creuse: f32,
    repartition: [u32; 3], // nourrices, ouvrières, soldates (en dixièmes)
    jour: u32,
    minuterie: f32,
    attaque: Option<f32>,
    message: String,
    record: i64,
    points: Vec<(f32, f32, f32)>,
}

impl FourmiReine {
    pub fn new() -> Self {
        let points = (0..200).map(|_| (entre(0.0, 1.0), entre(0.0, 1.0), entre(0.0, 6.0))).collect();
        FourmiReine { fourmis: 10.0, oeufs: 5.0, nourriture: 30.0, salles: 1, creuse: 0.0, repartition: [3, 5, 2], jour: 1, minuterie: 1.5, attaque: None, message: "La reine a fondé sa colonie".into(), record: 10, points }
    }
}

impl Jeu for FourmiReine {
    fn maj(&mut self, dt: f32, e: &Entree) {
        for p in &mut self.points {
            p.2 += dt;
        }
        for k in 0..3 {
            let y = 250.0 + k as f32 * 40.0;
            if appui(e, 420.0, y, 34.0, 30.0) && self.repartition[k] > 0 {
                self.repartition[k] -= 1;
                self.repartition[(k + 1) % 3] += 1;
            }
            if appui(e, 590.0, y, 34.0, 30.0) && self.repartition[k] < 10 {
                let autre = if self.repartition[(k + 1) % 3] > 0 { (k + 1) % 3 } else { (k + 2) % 3 };
                if self.repartition[autre] > 0 {
                    self.repartition[autre] -= 1;
                    self.repartition[k] += 1;
                }
            }
        }
        self.minuterie -= dt;
        if self.minuterie > 0.0 {
            return;
        }
        self.minuterie = 1.5;
        self.jour += 1;
        let [n, o, s] = self.repartition.map(|r| r as f32 / 10.0 * self.fourmis);
        // les ouvrières ramènent à manger et creusent ; les nourrices font éclore les œufs
        self.nourriture += o * 0.6 * entre(0.6, 1.3);
        self.creuse += o * 0.05;
        if self.creuse >= self.salles as f32 * 3.0 {
            self.creuse = 0.0;
            self.salles += 1;
            self.message = format!("Une nouvelle salle est creusée ({} salles)", self.salles);
        }
        let place = self.salles as f32 * 25.0;
        if self.nourriture > 2.0 && self.fourmis + self.oeufs < place {
            self.oeufs += 3.0;
            self.nourriture -= 2.0;
        }
        let eclosions = self.oeufs.min(n * 0.3 + 0.5);
        self.oeufs -= eclosions;
        self.fourmis += eclosions;
        self.nourriture -= self.fourmis * 0.1;
        if self.nourriture < 0.0 {
            self.fourmis = (self.fourmis + self.nourriture).max(1.0);
            self.nourriture = 0.0;
            self.message = "La colonie a faim !".into();
        }
        if self.attaque.is_none() && rnd() < 0.06 {
            self.attaque = Some(5.0 + self.jour as f32 * 0.4);
            self.message = "🕷 Une araignée attaque !".into();
        }
        if let Some(force) = self.attaque.take() {
            if s * 1.0 >= force {
                self.message = "Les soldates ont chassé l'araignée".into();
                self.nourriture += force;
            } else {
                let pertes = (force - s).min(self.fourmis - 1.0);
                self.fourmis -= pertes;
                self.message = format!("L'araignée a dévoré {:.0} fourmis…", pertes);
            }
        }
        self.record = self.record.max(self.fourmis as i64);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(110, 80, 50));
        t.rect(0.0, 0.0, L, 40.0, rgb(120, 180, 90));
        // les salles du nid
        for k in 0..self.salles.min(12) {
            let (x, y) = (60.0 + (k % 4) as f32 * 85.0, 90.0 + (k / 4) as f32 * 90.0);
            t.rect_rond(x - 35.0, y - 22.0, 70.0, 44.0, 20.0, rgb(70, 45, 25));
            if k > 0 {
                let (px, py) = (60.0 + ((k - 1) % 4) as f32 * 85.0, 90.0 + ((k - 1) / 4) as f32 * 90.0);
                t.trait_(px, py, x, y, 8.0, rgb(70, 45, 25));
            }
        }
        t.trait_(60.0, 40.0, 60.0, 70.0, 8.0, rgb(70, 45, 25));
        t.rond(60.0, 92.0, 9.0, rgb(150, 60, 30));
        let montre = (self.fourmis as usize).min(self.points.len());
        let n = self.salles.min(12) as usize;
        for p in self.points.iter().take(montre) {
            let k = ((p.0 * n as f32) as usize).min(n - 1);
            let (x, y) = (60.0 + (k % 4) as f32 * 85.0 + (p.2.sin() * 25.0 * p.1), 90.0 + (k / 4) as f32 * 90.0 + (p.2 * 1.3).cos() * 12.0 * p.1);
            t.rond(x, y, 2.0, gris(15));
        }
        if self.attaque.is_some() {
            t.texte(500.0, 20.0, "🕷", 26.0, Color32::BLACK);
        }
        t.texte_g(380.0, 60.0, &format!("Jour {}", self.jour), 14.0, Color32::WHITE);
        t.texte_g(380.0, 85.0, &format!("🐜 {:.0} fourmis (record {})", self.fourmis, self.record), 13.0, Color32::WHITE);
        t.texte_g(380.0, 108.0, &format!("🥚 {:.0} œufs", self.oeufs), 13.0, Color32::WHITE);
        t.texte_g(380.0, 131.0, &format!("🍃 {:.0} de nourriture", self.nourriture), 13.0, Color32::WHITE);
        t.texte_g(380.0, 154.0, &format!("🕳 {} salles (place pour {})", self.salles, self.salles * 25), 13.0, Color32::WHITE);
        t.jauge(380.0, 170.0, 240.0, 8.0, self.creuse / (self.salles as f32 * 3.0), rgb(200, 160, 100));
        for (k, n) in ["Nourrices", "Ouvrières", "Soldates"].iter().enumerate() {
            let y = 250.0 + k as f32 * 40.0;
            bouton(t, 420.0, y, 34.0, 30.0, "−", true);
            t.texte(522.0, y + 15.0, &format!("{n} {} %", self.repartition[k] * 10), 12.0, Color32::WHITE);
            bouton(t, 590.0, y, 34.0, 30.0, "+", true);
        }
        t.texte_g(10.0, 385.0, &self.message, 12.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.record
    }
    fn fini(&self) -> bool {
        self.fourmis < 2.0 && self.oeufs < 1.0
    }
}

// ---------------- Vignoble ----------------

pub struct Vignoble {
    jour: u32,
    taille: bool,
    traite: u32,
    sucre: f32,
    pourri: f32,
    mildiou: f32,
    argent: f32,
    annee: u32,
    minuterie: f32,
    resultat: Option<String>,
    meilleure: i64,
}

impl Vignoble {
    pub fn new() -> Self {
        Vignoble { jour: 0, taille: false, traite: 0, sucre: 0.0, pourri: 0.0, mildiou: 0.0, argent: 1000.0, annee: 1, minuterie: 0.25, resultat: None, meilleure: 0 }
    }
    fn mois(&self) -> usize {
        (self.jour / 30) as usize % 12
    }
    fn vendanger(&mut self) {
        let acide = (0.8 - self.sucre).max(0.0);
        let qualite = ((self.sucre.min(1.0) - acide - self.pourri - self.mildiou * 0.5 + if self.taille { 0.15 } else { 0.0 }) * 100.0).clamp(0.0, 100.0);
        let quantite = (1.0 - self.mildiou * 0.6 - self.pourri * 0.5) * if self.taille { 0.85 } else { 1.0 };
        let gain = quantite * 3000.0 * (0.3 + qualite / 70.0);
        self.argent += gain;
        self.meilleure = self.meilleure.max(qualite as i64);
        let note = if qualite > 80.0 { "un grand cru !" } else if qualite > 55.0 { "un bon vin" } else if qualite > 30.0 { "un petit vin" } else { "de la piquette…" };
        self.resultat = Some(format!("Millésime {} : qualité {:.0}/100, {} (+{})", self.annee, qualite, note, euros(gain)));
        self.jour = 300;
    }
}

impl Jeu for Vignoble {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.resultat.is_some() {
            if e.clic {
                self.resultat = None;
                self.annee += 1;
                self.jour = 0;
                self.taille = false;
                self.traite = 0;
                self.sucre = 0.0;
                self.pourri = 0.0;
                self.mildiou = 0.0;
                self.argent -= 800.0;
            }
            return;
        }
        let m = self.mois();
        if appui(e, 20.0, 340.0, 140.0, 40.0) && m <= 2 && !self.taille {
            self.taille = true;
        }
        if appui(e, 170.0, 340.0, 140.0, 40.0) && (3..=6).contains(&m) && self.argent >= 100.0 {
            self.argent -= 100.0;
            self.traite += 1;
            self.mildiou = (self.mildiou - 0.15).max(0.0);
        }
        if appui(e, 320.0, 340.0, 140.0, 40.0) && (7..=10).contains(&m) {
            self.vendanger();
            return;
        }
        self.minuterie -= dt;
        if self.minuterie > 0.0 {
            return;
        }
        self.minuterie = 0.25;
        self.jour += 2;
        let pluie = rnd() < 0.3;
        if (4..=7).contains(&m) && pluie {
            self.mildiou = (self.mildiou + 0.02 / (1.0 + self.traite as f32)).min(1.0);
        }
        if m >= 7 {
            self.sucre += 0.012 * if pluie { 0.5 } else { 1.0 };
        }
        if self.sucre > 0.95 {
            self.pourri += if pluie { 0.03 } else { 0.01 };
        }
        if self.jour >= 330 {
            self.vendanger();
        }
    }
    fn dessiner(&self, t: &Toile) {
        let m = self.mois();
        let mois = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"][m];
        t.fond(if m < 2 || m == 11 { rgb(200, 210, 220) } else { rgb(150, 200, 240) });
        t.rect(0.0, 150.0, L, 250.0, rgb(150, 120, 70));
        let feuilles = match m {
            0..=2 => 0.0,
            3 => 0.4,
            4..=8 => 1.0,
            _ => 0.6,
        };
        for r in 0..5 {
            let y = 170.0 + r as f32 * 32.0;
            t.trait_(20.0, y, 620.0, y, 2.0, rgb(90, 70, 40));
            for k in 0..14 {
                let x = 40.0 + k as f32 * 43.0;
                t.trait_(x, y, x, y - 14.0, 3.0, rgb(90, 60, 30));
                if feuilles > 0.0 {
                    let c = if m >= 9 { rgb(220, 140, 40) } else { Color32::from_rgb((60.0 + self.mildiou * 120.0) as u8, (150.0 - self.mildiou * 60.0) as u8, 50) };
                    t.rond(x, y - 16.0, 9.0 * feuilles, c);
                }
                if m >= 6 && m <= 9 {
                    let s = self.sucre.min(1.0);
                    let c = if self.pourri > 0.2 { rgb(90, 70, 60) } else { Color32::from_rgb((80.0 + s * 60.0) as u8, (140.0 - s * 120.0) as u8, (60.0 + s * 80.0) as u8) };
                    t.rond(x + 5.0, y - 6.0, 4.0, c);
                }
            }
        }
        t.texte_g(10.0, 16.0, &format!("Année {} · {} · {}", self.annee, mois, euros(self.argent)), 15.0, gris(20));
        t.texte_g(10.0, 40.0, &format!("Taille : {} · traitements : {} · mildiou {:.0} %", if self.taille { "faite" } else { "non" }, self.traite, self.mildiou * 100.0), 12.0, gris(30));
        t.texte_g(10.0, 60.0, "Sucre du raisin :", 12.0, gris(30));
        t.jauge(120.0, 55.0, 200.0, 10.0, self.sucre.min(1.0), rgb(160, 40, 120));
        t.rect(120.0 + 0.85 * 200.0, 52.0, 2.0, 16.0, gris(20));
        t.texte_g(10.0, 80.0, &format!("Pourriture : {:.0} %", self.pourri * 100.0), 12.0, gris(30));
        bouton(t, 20.0, 340.0, 140.0, 40.0, "✂ Tailler (hiver)", m <= 2 && !self.taille);
        bouton(t, 170.0, 340.0, 140.0, 40.0, "💧 Traiter 100 €", (3..=6).contains(&m) && self.argent >= 100.0);
        bouton(t, 320.0, 340.0, 140.0, 40.0, "🍇 Vendanger !", (7..=10).contains(&m));
        if let Some(r) = &self.resultat {
            bravo(t, &format!("{r} · clic pour l'année suivante"));
        }
    }
    fn score(&self) -> i64 {
        self.meilleure
    }
    fn fini(&self) -> bool {
        self.argent < -1000.0
    }
}

// ---------------- Base sous-marine ----------------

const MODULES: [(&str, &str, f32); 4] = [("Oxygène", "🫧", 300.0), ("Énergie", "⚡", 250.0), ("Ferme d'algues", "🌿", 200.0), ("Couchettes", "🛏", 150.0)];

pub struct BaseMarine {
    modules: Vec<usize>,
    fuites: Vec<(usize, f32)>,
    equipage: u32,
    oxygene: f32,
    energie: f32,
    nourriture: f32,
    eau: f32,
    credits: f32,
    jours: f32,
    message: String,
}

impl BaseMarine {
    pub fn new() -> Self {
        BaseMarine { modules: vec![0, 1, 2, 3], fuites: vec![], equipage: 2, oxygene: 80.0, energie: 80.0, nourriture: 80.0, eau: 0.0, credits: 500.0, jours: 0.0, message: "Bienvenue à 200 m de profondeur".into() }
    }
    fn pos(i: usize) -> (f32, f32) {
        (40.0 + (i % 6) as f32 * 70.0, 150.0 + (i / 6) as f32 * 70.0)
    }
}

impl Jeu for BaseMarine {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.jours += dt / 5.0;
        let compte = |k: usize| self.modules.iter().filter(|m| **m == k).count() as f32;
        let (o, en, f, c) = (compte(0), compte(1), compte(2), compte(3));
        let marche = if self.energie > 0.0 { 1.0 } else { 0.2 };
        let eq = self.equipage as f32;
        self.oxygene = (self.oxygene + (o * 2.0 * marche - eq * 1.0) * dt).clamp(0.0, 100.0);
        self.energie = (self.energie + (en * 3.0 - self.modules.len() as f32 * 0.6) * dt).clamp(0.0, 100.0);
        self.nourriture = (self.nourriture + (f * 1.5 * marche - eq * 0.6) * dt).clamp(0.0, 100.0);
        self.credits += eq * dt * 3.0;
        if self.equipage < (c * 2.0) as u32 && rnd() < dt * 0.05 && self.oxygene > 50.0 && self.nourriture > 50.0 {
            self.equipage += 1;
            self.message = "Un nouveau chercheur arrive par le sas".into();
        }
        if rnd() < dt * 0.12 * (1.0 + self.jours / 20.0) {
            self.fuites.push((de(self.modules.len()), 0.0));
        }
        for fu in &mut self.fuites {
            fu.1 += dt;
        }
        self.eau += self.fuites.len() as f32 * dt * 1.5;
        self.eau = (self.eau - dt * 0.5).max(0.0);
        if e.clic {
            if let Some(s) = e.souris {
                let avant = self.fuites.len();
                self.fuites.retain(|f| {
                    let (x, y) = Self::pos(f.0);
                    !dans(s.x, s.y, x, y, 64.0, 64.0)
                });
                if self.fuites.len() < avant {
                    self.message = "Fuite colmatée !".into();
                }
            }
        }
        for k in 0..4 {
            if appui(e, 20.0 + k as f32 * 152.0, 350.0, 146.0, 40.0) && self.credits >= MODULES[k].2 && self.modules.len() < 18 {
                self.credits -= MODULES[k].2;
                self.modules.push(k);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(10, 40, 70));
        for k in 0..20 {
            let x = (k as f32 * 53.0 + self.jours * 30.0) % L;
            t.rond(x, 120.0 - (k as f32 * 17.0 + self.jours * 40.0) % 100.0, 2.0, Color32::from_white_alpha(60));
        }
        t.rect(0.0, 370.0 - 20.0, L, 50.0, rgb(60, 70, 60));
        for (i, &m) in self.modules.iter().enumerate() {
            let (x, y) = Self::pos(i);
            t.rect_rond(x, y, 64.0, 64.0, 14.0, rgb(160, 170, 180));
            t.cercle(x + 32.0, y + 32.0, 22.0, 2.0, rgb(80, 180, 220));
            t.texte(x + 32.0, y + 28.0, MODULES[m].1, 20.0, Color32::WHITE);
            t.texte(x + 32.0, y + 54.0, MODULES[m].0.split(' ').next().unwrap_or(""), 9.0, gris(30));
            if i + 1 < self.modules.len() && (i + 1) % 6 != 0 {
                t.rect(x + 64.0, y + 26.0, 6.0, 12.0, gris(140));
            }
        }
        for &(i, age) in &self.fuites {
            let (x, y) = Self::pos(i);
            t.texte(x + 50.0, y + 10.0 - (age * 4.0).sin() * 3.0, "💦", 18.0, Color32::WHITE);
        }
        for (k, (n, v, c)) in [("O₂", self.oxygene, rgb(120, 220, 250)), ("Énergie", self.energie, rgb(250, 220, 60)), ("Nourriture", self.nourriture, rgb(120, 220, 120)), ("Eau dans la base", self.eau, rgb(240, 90, 80))].into_iter().enumerate() {
            let x = 10.0 + k as f32 * 158.0;
            t.texte_g(x, 14.0, &format!("{n} {:.0}", v), 12.0, Color32::WHITE);
            t.jauge(x, 26.0, 148.0, 8.0, v / 100.0, c);
        }
        t.texte_g(10.0, 56.0, &format!("Jour {:.0} · {} chercheurs · {:.0} crédits", self.jours, self.equipage, self.credits), 13.0, Color32::WHITE);
        t.texte_g(10.0, 76.0, &self.message, 12.0, rgb(160, 220, 250));
        for (k, &(n, d, prix)) in MODULES.iter().enumerate() {
            bouton(t, 20.0 + k as f32 * 152.0, 350.0, 146.0, 40.0, &format!("{d} {n} ({prix:.0})"), self.credits >= prix);
        }
    }
    fn score(&self) -> i64 {
        self.jours as i64
    }
    fn fini(&self) -> bool {
        self.oxygene <= 0.0 || self.eau >= 100.0
    }
}

// ---------------- Compagnie aérienne ----------------

const VILLES_AIR: [(&str, f32, f32, f32); 10] = [
    ("Paris", 300.0, 120.0, 11.0), ("Londres", 270.0, 90.0, 9.0), ("Madrid", 230.0, 220.0, 6.0), ("Rome", 390.0, 220.0, 4.0), ("Berlin", 410.0, 85.0, 4.0),
    ("New York", 40.0, 130.0, 19.0), ("Dakar", 160.0, 340.0, 3.0), ("Le Caire", 540.0, 330.0, 20.0), ("Moscou", 590.0, 50.0, 12.0), ("Istanbul", 530.0, 220.0, 15.0),
];

pub struct Aerienne {
    lignes: Vec<(usize, usize, f32)>,
    choisi: Option<usize>,
    argent: f32,
    kerosene: f32,
    mois: u32,
    minuterie: f32,
    passagers: i64,
    message: String,
}

impl Aerienne {
    pub fn new() -> Self {
        Aerienne { lignes: vec![], choisi: None, argent: 2_000_000.0, kerosene: 1.0, mois: 1, minuterie: 4.0, passagers: 0, message: "Clique Paris puis Londres pour ouvrir ta première ligne".into() }
    }
    fn distance(a: usize, b: usize) -> f32 {
        dist((VILLES_AIR[a].1, VILLES_AIR[a].2), (VILLES_AIR[b].1, VILLES_AIR[b].2))
    }
}

impl Jeu for Aerienne {
    fn maj(&mut self, dt: f32, e: &Entree) {
        for l in &mut self.lignes {
            l.2 = (l.2 + dt * 60.0 / Self::distance(l.0, l.1).max(1.0)) % 2.0;
        }
        if e.clic {
            if let Some(s) = e.souris {
                if let Some(v) = (0..10).find(|&k| dist((s.x, s.y), (VILLES_AIR[k].1, VILLES_AIR[k].2)) < 14.0) {
                    match self.choisi {
                        Some(a) if a != v => {
                            let deja = self.lignes.iter().position(|l| (l.0 == a && l.1 == v) || (l.0 == v && l.1 == a));
                            if let Some(i) = deja {
                                self.lignes.remove(i);
                                self.argent += 300_000.0;
                                self.message = "Ligne fermée, l'avion est revendu 300 000 €".into();
                            } else if self.argent >= 500_000.0 {
                                self.argent -= 500_000.0;
                                self.lignes.push((a, v, 0.0));
                                self.message = format!("Nouvelle ligne {} ↔ {} (avion 500 000 €)", VILLES_AIR[a].0, VILLES_AIR[v].0);
                            } else {
                                self.message = "Pas assez d'argent pour un avion".into();
                            }
                            self.choisi = None;
                        }
                        _ => self.choisi = Some(v),
                    }
                }
            }
        }
        self.minuterie -= dt;
        if self.minuterie > 0.0 {
            return;
        }
        self.minuterie = 4.0;
        self.mois += 1;
        self.kerosene = (self.kerosene + entre(-0.15, 0.15)).clamp(0.5, 2.0);
        let mut bilan = 0.0;
        let mut voyageurs = 0.0;
        for &(a, b, _) in &self.lignes {
            let d = Self::distance(a, b);
            let concurrence = self.lignes.iter().filter(|l| l.0 == a || l.1 == a || l.0 == b || l.1 == b).count() as f32;
            let demande = (VILLES_AIR[a].3 * VILLES_AIR[b].3).sqrt() * 600.0 * entre(0.8, 1.2) / concurrence.sqrt();
            let pax = demande.min(180.0 * 30.0);
            let prix = 40.0 + d * 0.6;
            let cout = d * 30.0 * 6.0 * self.kerosene + 60_000.0;
            bilan += pax * prix - cout;
            voyageurs += pax;
        }
        self.argent += bilan;
        self.passagers += voyageurs as i64;
        if !self.lignes.is_empty() {
            self.message = format!("Mois {} : {:.0} passagers, bilan {} (kérosène × {:.2})", self.mois, voyageurs, euros(bilan), self.kerosene);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 80, 130));
        // terres approximatives
        t.rect_rond(180.0, 50.0, 460.0, 190.0, 40.0, rgb(90, 130, 80));
        t.rect_rond(140.0, 250.0, 480.0, 150.0, 40.0, rgb(170, 150, 90));
        t.rect_rond(0.0, 60.0, 90.0, 160.0, 30.0, rgb(90, 130, 80));
        for &(a, b, p) in &self.lignes {
            let (pa, pb) = ((VILLES_AIR[a].1, VILLES_AIR[a].2), (VILLES_AIR[b].1, VILLES_AIR[b].2));
            t.trait_(pa.0, pa.1, pb.0, pb.1, 2.0, Color32::from_white_alpha(150));
            let k = if p < 1.0 { p } else { 2.0 - p };
            t.texte(pa.0 + (pb.0 - pa.0) * k, pa.1 + (pb.1 - pa.1) * k, "✈", 14.0, Color32::WHITE);
        }
        for (k, &(n, x, y, pop)) in VILLES_AIR.iter().enumerate() {
            t.rond(x, y, 4.0 + pop * 0.4, if self.choisi == Some(k) { rgb(250, 200, 60) } else { rgb(240, 90, 80) });
            t.texte(x, y + 16.0, n, 11.0, Color32::WHITE);
        }
        t.rect(0.0, 0.0, L, 24.0, Color32::from_black_alpha(140));
        t.texte_g(8.0, 12.0, &format!("{} · {} lignes · {} passagers", euros(self.argent), self.lignes.len(), self.passagers), 13.0, Color32::WHITE);
        t.rect(0.0, 376.0, L, 24.0, Color32::from_black_alpha(140));
        t.texte_g(8.0, 388.0, &self.message, 11.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.passagers
    }
    fn fini(&self) -> bool {
        self.argent < -1_000_000.0
    }
}

// ---------------- Volcan ----------------

const VW: usize = 64;
const VH: usize = 38;

pub struct Volcan {
    hauteur: Vec<f32>,
    lave: Vec<f32>,
    murs: Vec<bool>,
    maisons: Vec<(usize, bool)>,
    pierres: u32,
    eruption: f32,
    vague: u32,
    message: String,
}

impl Volcan {
    pub fn new() -> Self {
        let mut hauteur = vec![0.0; VW * VH];
        for y in 0..VH {
            for x in 0..VW {
                let d = dist((x as f32, y as f32), (32.0, 4.0));
                hauteur[y * VW + x] = 60.0 - d * 1.4 + entre(-1.5, 1.5);
            }
        }
        let mut maisons = vec![];
        while maisons.len() < 12 {
            let i = (22 + de(VH - 24)) * VW + 4 + de(VW - 8);
            if !maisons.iter().any(|&(j, _): &(usize, bool)| j == i) {
                maisons.push((i, true));
            }
        }
        Volcan { hauteur, lave: vec![0.0; VW * VH], murs: vec![false; VW * VH], maisons, pierres: 60, eruption: 8.0, vague: 0, message: "Le volcan gronde… construis des murs avant l'éruption !".into() }
    }
}

impl Jeu for Volcan {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let c = 10.0;
        if let Some(s) = e.souris {
            if (e.clic || e.tenu) && s.y > 20.0 {
                let (x, y) = ((s.x / c) as usize, ((s.y - 20.0) / c) as usize);
                if x < VW && y < VH {
                    let i = y * VW + x;
                    if !self.murs[i] && self.pierres > 0 && self.lave[i] < 0.1 {
                        self.murs[i] = true;
                        self.pierres -= 1;
                    }
                }
            }
        }
        self.eruption -= dt;
        if self.eruption <= 0.0 {
            // le cratère crache de la lave pendant quelques secondes
            for dx in -1..=1i32 {
                self.lave[4 * VW + (32 + dx) as usize] += dt * 8.0;
            }
            if self.eruption < -6.0 {
                self.vague += 1;
                self.eruption = 12.0;
                self.pierres += 40;
                self.message = format!("Éruption n°{} finie, +40 pierres. La prochaine sera plus forte !", self.vague);
            }
        }
        // la lave coule vers le voisin le plus bas
        let mut nv = self.lave.clone();
        for y in 0..VH {
            for x in 0..VW {
                let i = y * VW + x;
                if self.lave[i] < 0.05 {
                    continue;
                }
                let surface = self.hauteur[i] + self.lave[i];
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx as usize >= VW || ny as usize >= VH {
                        continue;
                    }
                    let j = ny as usize * VW + nx as usize;
                    if self.murs[j] {
                        continue;
                    }
                    let ecart = surface - (self.hauteur[j] + self.lave[j]);
                    if ecart > 0.0 {
                        let part = (ecart * 0.12 * dt * 10.0).min(self.lave[i] * 0.15);
                        nv[i] -= part;
                        nv[j] += part;
                    }
                }
            }
        }
        // la lave refroidit et devient de la roche, ce qui change la pente
        for (v, h) in nv.iter_mut().zip(self.hauteur.iter_mut()) {
            let dure = (*v * dt * 0.04).min(*v);
            *v -= dure;
            *h += dure;
        }
        self.lave = nv;
        for m in &mut self.maisons {
            if m.1 && self.lave[m.0] > 0.3 {
                m.1 = false;
                self.message = "🔥 Une maison a brûlé !".into();
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 40, 50));
        let c = 10.0;
        for i in 0..VW * VH {
            let (x, y) = ((i % VW) as f32 * c, 20.0 + (i / VW) as f32 * c);
            let h = (self.hauteur[i] / 60.0).clamp(0.0, 1.0);
            let col = if self.lave[i] > 0.05 {
                let k = self.lave[i].min(1.0);
                Color32::from_rgb(200 + (k * 55.0) as u8, (60.0 + k * 120.0) as u8, 20)
            } else if self.murs[i] {
                gris(150)
            } else {
                Color32::from_rgb((70.0 + h * 60.0) as u8, (120.0 - h * 60.0) as u8, (50.0 + h * 20.0) as u8)
            };
            t.rect(x, y, c, c, col);
        }
        t.rond(32.0 * c + 5.0, 20.0 + 4.0 * c + 5.0, 16.0, rgb(60, 30, 25));
        t.rond(32.0 * c + 5.0, 20.0 + 4.0 * c + 5.0, 9.0, if self.eruption <= 0.0 { rgb(255, 160, 40) } else { rgb(140, 50, 30) });
        for &(i, vivante) in &self.maisons {
            let (x, y) = ((i % VW) as f32 * c + 5.0, 20.0 + (i / VW) as f32 * c + 5.0);
            t.texte(x, y, if vivante { "🏠" } else { "🔥" }, 14.0, Color32::WHITE);
        }
        let debout = self.maisons.iter().filter(|m| m.1).count();
        t.texte_g(6.0, 10.0, &format!("🏠 {debout}/12 · 🪨 {} pierres · {}", self.pierres, if self.eruption > 0.0 { format!("éruption dans {:.0} s", self.eruption) } else { "ÉRUPTION !".into() }), 12.0, Color32::WHITE);
        t.texte_g(330.0, 10.0, &self.message, 11.0, rgb(255, 200, 120));
    }
    fn score(&self) -> i64 {
        self.vague as i64 * 10 + self.maisons.iter().filter(|m| m.1).count() as i64
    }
    fn fini(&self) -> bool {
        self.maisons.iter().all(|m| !m.1)
    }
}

// ---------------- Empire spatial ----------------

struct Planete {
    x: f32,
    y: f32,
    proprio: u8, // 0 libre, 1 toi, 2 l'ennemi
    vaisseaux: u32,
    prod: u32,
}

pub struct Empire {
    planetes: Vec<Planete>,
    flottes: Vec<(u8, usize, usize, u32, u32)>, // camp, de, vers, vaisseaux, tours restants
    choisi: Option<usize>,
    tour: u32,
    message: String,
}

impl Empire {
    pub fn new() -> Self {
        let mut planetes: Vec<Planete> = vec![];
        while planetes.len() < 14 {
            let (x, y) = (entre(40.0, 600.0), entre(50.0, 330.0));
            if planetes.iter().all(|p| dist((p.x, p.y), (x, y)) > 70.0) {
                planetes.push(Planete { x, y, proprio: 0, vaisseaux: 3 + de(8) as u32, prod: 1 + de(4) as u32 });
            }
        }
        let gauche = (0..14).min_by(|&a, &b| planetes[a].x.total_cmp(&planetes[b].x)).unwrap_or(0);
        let droite = (0..14).max_by(|&a, &b| planetes[a].x.total_cmp(&planetes[b].x)).unwrap_or(1);
        planetes[gauche].proprio = 1;
        planetes[gauche].vaisseaux = 20;
        planetes[gauche].prod = 3;
        planetes[droite].proprio = 2;
        planetes[droite].vaisseaux = 20;
        planetes[droite].prod = 3;
        Empire { planetes, flottes: vec![], choisi: None, tour: 1, message: "Clique ta planète bleue, puis une cible".into() }
    }
    fn envoyer(&mut self, camp: u8, a: usize, b: usize) {
        let n = self.planetes[a].vaisseaux / 2;
        if n == 0 || a == b {
            return;
        }
        self.planetes[a].vaisseaux -= n;
        let d = dist((self.planetes[a].x, self.planetes[a].y), (self.planetes[b].x, self.planetes[b].y));
        self.flottes.push((camp, a, b, n, (d / 120.0).ceil() as u32));
    }
    fn fin_du_tour(&mut self) {
        // l'ennemi joue : il attaque la cible la plus faible proche de ses planètes fortes
        let siennes: Vec<usize> = (0..self.planetes.len()).filter(|&i| self.planetes[i].proprio == 2).collect();
        for a in siennes {
            if self.planetes[a].vaisseaux < 12 {
                continue;
            }
            let cible = (0..self.planetes.len()).filter(|&b| self.planetes[b].proprio != 2).min_by(|&x, &y| {
                let cx = self.planetes[x].vaisseaux as f32 + dist((self.planetes[a].x, self.planetes[a].y), (self.planetes[x].x, self.planetes[x].y)) * 0.05;
                let cy = self.planetes[y].vaisseaux as f32 + dist((self.planetes[a].x, self.planetes[a].y), (self.planetes[y].x, self.planetes[y].y)) * 0.05;
                cx.total_cmp(&cy)
            });
            if let Some(b) = cible {
                if self.planetes[a].vaisseaux / 2 > self.planetes[b].vaisseaux {
                    self.envoyer(2, a, b);
                }
            }
        }
        for p in &mut self.planetes {
            if p.proprio != 0 {
                p.vaisseaux += p.prod;
            }
        }
        let mut arrivees = vec![];
        for f in &mut self.flottes {
            f.4 = f.4.saturating_sub(1);
            if f.4 == 0 {
                arrivees.push((f.0, f.2, f.3));
            }
        }
        self.flottes.retain(|f| f.4 > 0);
        for (camp, b, n) in arrivees {
            let p = &mut self.planetes[b];
            if p.proprio == camp {
                p.vaisseaux += n;
            } else if n > p.vaisseaux {
                p.vaisseaux = n - p.vaisseaux;
                p.proprio = camp;
                self.message = if camp == 1 { "Planète conquise !".into() } else { "L'ennemi t'a pris une planète…".into() };
            } else {
                p.vaisseaux -= n;
            }
        }
        self.tour += 1;
    }
    fn compte(&self, camp: u8) -> usize {
        self.planetes.iter().filter(|p| p.proprio == camp).count()
    }
}

impl Jeu for Empire {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if appui(e, 500.0, 356.0, 130.0, 36.0) || e.solo.appui[4] {
            self.fin_du_tour();
            return;
        }
        if e.clic {
            if let Some(s) = e.souris {
                if let Some(k) = (0..self.planetes.len()).find(|&k| dist((s.x, s.y), (self.planetes[k].x, self.planetes[k].y)) < 22.0) {
                    match self.choisi {
                        Some(a) if a != k => {
                            self.envoyer(1, a, k);
                            self.choisi = None;
                        }
                        _ if self.planetes[k].proprio == 1 => self.choisi = Some(k),
                        _ => self.choisi = None,
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(8, 8, 25));
        for k in 0..60 {
            t.rond((k as f32 * 97.0) % L, (k as f32 * 53.0) % H, 1.0, Color32::from_white_alpha(90));
        }
        for f in &self.flottes {
            let (a, b) = (&self.planetes[f.1], &self.planetes[f.2]);
            let total = (dist((a.x, a.y), (b.x, b.y)) / 120.0).ceil();
            let k = 1.0 - f.4 as f32 / total.max(1.0);
            let (x, y) = (a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k);
            t.trait_(a.x, a.y, b.x, b.y, 1.0, if f.0 == 1 { Color32::from_rgba_unmultiplied(90, 160, 255, 60) } else { Color32::from_rgba_unmultiplied(255, 90, 90, 60) });
            t.texte(x, y, &format!("▶{}", f.3), 11.0, if f.0 == 1 { rgb(120, 180, 255) } else { rgb(255, 120, 120) });
        }
        for (k, p) in self.planetes.iter().enumerate() {
            let c = [gris(140), rgb(70, 140, 250), rgb(240, 80, 80)][p.proprio as usize];
            t.rond(p.x, p.y, 10.0 + p.prod as f32 * 3.0, c);
            if self.choisi == Some(k) {
                t.cercle(p.x, p.y, 26.0, 2.0, rgb(255, 220, 80));
            }
            t.texte(p.x, p.y, &p.vaisseaux.to_string(), 12.0, Color32::WHITE);
            t.texte(p.x, p.y + 20.0 + p.prod as f32 * 3.0, &format!("+{}", p.prod), 9.0, gris(170));
        }
        t.texte_g(10.0, 14.0, &format!("Tour {} · tes planètes {} · ennemi {} · {}", self.tour, self.compte(1), self.compte(2), self.message), 13.0, Color32::WHITE);
        bouton(t, 500.0, 356.0, 130.0, 36.0, "Fin du tour ▶", true);
        if self.compte(2) == 0 {
            bravo(t, &format!("Victoire en {} tours ! L'empire est à toi", self.tour));
        }
    }
    fn score(&self) -> i64 {
        self.compte(1) as i64 * 10 + if self.compte(2) == 0 { (200 - self.tour as i64).max(0) } else { 0 }
    }
    fn fini(&self) -> bool {
        self.compte(1) == 0 && !self.flottes.iter().any(|f| f.0 == 1) || (self.compte(2) == 0 && !self.flottes.iter().any(|f| f.0 == 2))
    }
}
