//! Salle de gestion, jeux 1 : camion de livraison, zoo, burgers, boulangerie, club de foot, grue de chantier,
//! station de ski, aéroport, train à l'heure, colonie sur Mars, potager, ruche.
use crate::arcade::*;
use crate::casse1::bravo;
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🚚 Camion de livraison", aide: "Accepte des livraisons à droite, clique une ville pour y rouler. Fais le plein et dors quand il faut. Livre à l'heure !", creer: || Box::new(Camion::new()) },
        Def { nom: "🦁 Mon zoo", aide: "Achète des animaux pour les enclos vides, règle le prix du billet, embauche des soigneurs. Les visiteurs viennent selon l'attrait et la propreté.", creer: || Box::new(Zoo::new()) },
        Def { nom: "🍔 Burgers", aide: "Mets les steaks sur le grill, puis empile les ingrédients dans l'ordre de la commande et clique « Servir ». Attention au steak brûlé !", creer: || Box::new(Burgers::new()) },
        Def { nom: "🥖 Boulangerie", aide: "Choisis un produit, pétris (clique vite), enfourne, sors-le quand il est doré, puis vends-le aux clients qui le demandent.", creer: || Box::new(Boulangerie::new()) },
        Def { nom: "⚽ Club de foot", aide: "Joue les matchs du championnat, achète et vends des joueurs. Ton équipe joue avec tes 11 meilleurs joueurs.", creer: || Box::new(ClubFoot::new()) },
        Def { nom: "🏗 Grue de chantier", aide: "Q/D ou ◀ ▶ : chariot. Z/S ou ▲ ▼ : crochet. Espace : attraper ou lâcher. Pose les poutres dans les cadres pointillés.", creer: || Box::new(Grue::new()) },
        Def { nom: "⛷ Station de ski", aide: "Construis des remontées, des pistes et des canons à neige. Règle le forfait. Les skieurs viennent s'il y a de la neige !", creer: || Box::new(Ski::new()) },
        Def { nom: "🛫 Tour de contrôle", aide: "Clique un avion puis une piste : il atterrit, va à une porte, embarque, puis clique-le et une piste pour qu'il décolle. Deux avions sur une piste = accident.", creer: || Box::new(Aeroport::new()) },
        Def { nom: "🚆 Train à l'heure", aide: "Z ou ▲ accélère, S ou ▼ freine. Arrête-toi au quai de chaque gare, à l'heure, sans dépasser les limites de vitesse.", creer: || Box::new(Train::new()) },
        Def { nom: "🚀 Colonie sur Mars", aide: "Construis des modules pour l'air, l'eau, la nourriture et l'énergie. Plus la colonie va bien, plus de colons arrivent. Gare aux tempêtes !", creer: || Box::new(Mars::new()) },
        Def { nom: "🥕 Potager", aide: "Choisis une graine puis clique une parcelle. Arrose (arrosoir), récolte quand c'est mûr. Chaque légume a sa saison.", creer: || Box::new(Potager::new()) },
        Def { nom: "🐝 Ma ruche", aide: "Répartis les abeilles entre butineuses, nourrices et gardiennes. Récolte le miel, mais garde-en pour l'hiver !", creer: || Box::new(Ruche::new()) },
    ]
}

/// Un bouton dessiné dans la scène.
pub fn bouton(t: &Toile, x: f32, y: f32, w: f32, h: f32, texte: &str, actif: bool) {
    t.rect_rond(x, y, w, h, 6.0, if actif { rgb(70, 110, 180) } else { rgb(110, 110, 120) });
    t.texte(x + w / 2.0, y + h / 2.0, texte, (h * 0.45).min(14.0), Color32::WHITE);
}

/// Vrai si on vient de cliquer dans ce rectangle.
pub fn appui(e: &Entree, x: f32, y: f32, w: f32, h: f32) -> bool {
    e.clic && e.souris.is_some_and(|s| dans(s.x, s.y, x, y, w, h))
}

pub fn euros(v: f32) -> String {
    let n = v.round() as i64;
    let s = n.abs().to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            r.push(' ');
        }
        r.push(c);
    }
    format!("{}{} €", if n < 0 { "-" } else { "" }, r)
}

pub fn melanger<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, de(i + 1));
    }
}

// ---------------- Camion de livraison ----------------

const VILLES: [(&str, f32, f32); 20] = [
    ("Paris", 2.35, 48.86), ("Lille", 3.06, 50.63), ("Rouen", 1.10, 49.44), ("Brest", -4.49, 48.39), ("Rennes", -1.68, 48.11),
    ("Nantes", -1.55, 47.22), ("Bordeaux", -0.58, 44.84), ("Toulouse", 1.44, 43.60), ("Montpellier", 3.88, 43.61), ("Marseille", 5.37, 43.30),
    ("Nice", 7.26, 43.70), ("Lyon", 4.84, 45.76), ("Grenoble", 5.72, 45.19), ("Strasbourg", 7.75, 48.58), ("Dijon", 5.04, 47.32),
    ("Clermont-Ferrand", 3.08, 45.78), ("Limoges", 1.26, 45.83), ("Tours", 0.69, 47.39), ("Reims", 4.03, 49.26), ("Metz", 6.18, 49.12),
];

const FRANCE: [(f32, f32); 23] = [
    (2.4, 51.05), (4.2, 49.95), (5.8, 49.5), (8.2, 49.0), (7.6, 47.6), (6.9, 47.4), (6.1, 46.2), (7.0, 45.9), (7.7, 44.2), (7.5, 43.8), (6.0, 43.1),
    (4.6, 43.4), (3.1, 42.4), (1.7, 42.5), (-1.8, 43.4), (-1.2, 46.0), (-2.2, 47.1), (-4.7, 48.0), (-4.6, 48.6), (-1.6, 48.7), (-1.9, 49.7), (0.2, 49.5), (1.6, 50.2),
];

const MARCHANDISES: [&str; 12] = ["pommes", "meubles", "livres", "vélos", "fromages", "jouets", "ordinateurs", "vin", "ciment", "fleurs", "lait", "pneus"];

fn carte(lon: f32, lat: f32) -> (f32, f32) {
    (40.0 + (lon + 5.0) * 36.0, 380.0 - (lat - 42.0) * 38.0)
}

fn km(a: usize, b: usize) -> f32 {
    let (_, lo1, la1) = VILLES[a];
    let (_, lo2, la2) = VILLES[b];
    let dx = (lo2 - lo1) * 111.0 * ((la1 + la2) / 2.0).to_radians().cos();
    let dy = (la2 - la1) * 111.0;
    (dx * dx + dy * dy).sqrt() * 1.25
}

struct Contrat {
    de: usize,
    a: usize,
    quoi: &'static str,
    paie: f32,
    limite: f32,
    etat: u8, // 0 offert, 1 accepté, 2 chargé
}

pub struct Camion {
    ville: usize,
    route: Option<(usize, f32)>,
    heure: f32,
    carburant: f32,
    fatigue: f32,
    argent: f32,
    gagne: f32,
    contrats: Vec<Contrat>,
    message: String,
}

impl Camion {
    pub fn new() -> Self {
        let mut c = Camion { ville: 0, route: None, heure: 8.0, carburant: 600.0, fatigue: 0.0, argent: 500.0, gagne: 0.0, contrats: vec![], message: "Accepte une livraison à droite".into() };
        for _ in 0..5 {
            c.offre();
        }
        c
    }
    fn offre(&mut self) {
        let de_ = de(VILLES.len());
        let mut a = de(VILLES.len());
        while a == de_ {
            a = de(VILLES.len());
        }
        let d = km(self.ville, de_) + km(de_, a);
        self.contrats.push(Contrat { de: de_, a, quoi: MARCHANDISES[de(MARCHANDISES.len())], paie: (km(de_, a) * 1.6 + 80.0).round(), limite: self.heure + d / 70.0 + 6.0 + entre(0.0, 8.0), etat: 0 });
    }
    fn arriver(&mut self) {
        let v = self.ville;
        let heure = self.heure;
        let mut gain = 0.0;
        let mut notes = vec![];
        for c in &mut self.contrats {
            if c.etat == 1 && c.de == v {
                c.etat = 2;
                notes.push(format!("chargé : {}", c.quoi));
            }
        }
        self.contrats.retain(|c| {
            if c.etat == 2 && c.a == v {
                let p = if heure <= c.limite { c.paie } else { c.paie / 2.0 };
                gain += p;
                notes.push(format!("{} livrés {}", c.quoi, if heure <= c.limite { "à l'heure" } else { "en retard" }));
                false
            } else {
                true
            }
        });
        self.argent += gain;
        self.gagne += gain;
        while self.contrats.len() < 6 {
            self.offre();
        }
        self.message = if notes.is_empty() { format!("Arrivé à {}", VILLES[v].0) } else { format!("{} : {}", VILLES[v].0, notes.join(", ")) };
    }
}

fn texte_heure(h: f32) -> String {
    let j = (h / 24.0) as u32 + 1;
    let hh = h % 24.0;
    format!("jour {j}, {:02}h{:02}", hh as u32, ((hh.fract()) * 60.0) as u32)
}

impl Jeu for Camion {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some((dest, ref mut fait)) = self.route {
            let total = km(self.ville, dest);
            let pas = dt * 70.0 * 1.5; // 1 seconde = 1,5 heure de route à 70 km/h
            *fait += pas;
            self.carburant -= pas;
            self.heure += pas / 70.0;
            self.fatigue += pas / 70.0;
            if self.carburant <= 0.0 {
                self.carburant = 0.0;
                self.argent -= 300.0;
                self.carburant = 150.0;
                self.message = "Panne sèche ! Dépanneuse : -300 €".into();
            }
            if *fait >= total {
                self.ville = dest;
                self.route = None;
                self.arriver();
            }
            return;
        }
        self.contrats.retain(|c| c.etat != 0 || c.limite > self.heure + 2.0);
        while self.contrats.len() < 6 {
            self.offre();
        }
        if appui(e, 490.0, 320.0, 70.0, 30.0) {
            let besoin = 600.0 - self.carburant;
            self.argent -= besoin * 0.55;
            self.carburant = 600.0;
            self.message = format!("Plein fait : -{}", euros(besoin * 0.55));
            return;
        }
        if appui(e, 565.0, 320.0, 70.0, 30.0) {
            self.heure += 8.0;
            self.fatigue = 0.0;
            self.message = "Bonne nuit ! 8 heures de repos".into();
            return;
        }
        for i in 0..self.contrats.len().min(6) {
            if appui(e, 490.0, 40.0 + i as f32 * 46.0, 145.0, 42.0) && self.contrats[i].etat == 0 {
                self.contrats[i].etat = 1;
                if self.contrats[i].de == self.ville {
                    self.arriver();
                }
                return;
            }
        }
        if e.clic {
            if let Some(s) = e.souris {
                if let Some(v) = (0..VILLES.len()).find(|&v| {
                    let (x, y) = carte(VILLES[v].1, VILLES[v].2);
                    dist((s.x, s.y), (x, y)) < 10.0
                }) {
                    if v != self.ville {
                        if self.fatigue >= 10.0 {
                            self.message = "Trop fatigué pour conduire : dors d'abord".into();
                        } else {
                            self.route = Some((v, 0.0));
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 200, 235));
        let centre = carte(2.5, 46.6);
        let pts: Vec<(f32, f32)> = FRANCE.iter().map(|&(a, b)| carte(a, b)).collect();
        for i in 0..pts.len() {
            t.poly(&[centre, pts[i], pts[(i + 1) % pts.len()]], rgb(225, 235, 200));
        }
        t.boucle(&pts, 1.5, rgb(120, 140, 100));
        for c in self.contrats.iter().filter(|c| c.etat > 0) {
            let (a, b) = (carte(VILLES[c.de].1, VILLES[c.de].2), carte(VILLES[c.a].1, VILLES[c.a].2));
            t.trait_(a.0, a.1, b.0, b.1, 1.5, if c.etat == 2 { rgb(230, 120, 40) } else { rgb(120, 120, 200) });
        }
        for (i, &(n, lo, la)) in VILLES.iter().enumerate() {
            let (x, y) = carte(lo, la);
            t.rond(x, y, if i == self.ville { 6.0 } else { 4.0 }, if i == self.ville { rgb(220, 60, 40) } else { gris(60) });
            t.texte(x, y - 10.0, n, 10.0, gris(40));
        }
        let (mut cx, mut cy) = carte(VILLES[self.ville].1, VILLES[self.ville].2);
        if let Some((d, fait)) = self.route {
            let (dx, dy) = carte(VILLES[d].1, VILLES[d].2);
            let k = (fait / km(self.ville, d)).min(1.0);
            cx += (dx - cx) * k;
            cy += (dy - cy) * k;
        }
        t.rect_rond(cx - 9.0, cy - 6.0, 18.0, 10.0, 2.0, rgb(240, 120, 30));
        t.rond(cx - 5.0, cy + 5.0, 2.5, gris(20));
        t.rond(cx + 5.0, cy + 5.0, 2.5, gris(20));
        t.rect(482.0, 0.0, 158.0, H, rgb(40, 45, 60));
        t.texte(561.0, 18.0, "Livraisons", 14.0, Color32::WHITE);
        for (i, c) in self.contrats.iter().take(6).enumerate() {
            let y = 40.0 + i as f32 * 46.0;
            let col = match c.etat {
                0 => rgb(70, 80, 100),
                1 => rgb(70, 90, 170),
                _ => rgb(170, 100, 40),
            };
            t.rect_rond(490.0, y, 145.0, 42.0, 5.0, col);
            t.texte_g(494.0, y + 9.0, &format!("{} → {}", VILLES[c.de].0, VILLES[c.a].0), 10.0, Color32::WHITE);
            t.texte_g(494.0, y + 22.0, &format!("{} · {}", c.quoi, euros(c.paie)), 10.0, rgb(255, 230, 150));
            t.texte_g(494.0, y + 34.0, &format!("avant {}", texte_heure(c.limite)), 9.0, gris(200));
        }
        bouton(t, 490.0, 320.0, 70.0, 30.0, "⛽ Plein", true);
        bouton(t, 565.0, 320.0, 70.0, 30.0, "🛏 Dormir", true);
        t.texte_g(490.0, 362.0, &format!("{} · {}", euros(self.argent), texte_heure(self.heure)), 11.0, Color32::WHITE);
        t.jauge(490.0, 372.0, 70.0, 7.0, self.carburant / 600.0, rgb(240, 200, 60));
        t.jauge(565.0, 372.0, 70.0, 7.0, 1.0 - self.fatigue / 10.0, rgb(120, 200, 255));
        t.texte_g(490.0, 388.0, "carburant      forme", 9.0, gris(180));
        t.texte_g(10.0, 390.0, &self.message, 12.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.gagne as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Mon zoo ----------------

const ANIMAUX: [(&str, &str, f32, f32, f32); 10] = [
    // nom, dessin, prix, attrait, nourriture par jour
    ("Lapins", "🐰", 300.0, 2.0, 5.0),
    ("Chèvres", "🐐", 500.0, 3.0, 8.0),
    ("Flamants", "🦩", 1200.0, 5.0, 15.0),
    ("Pingouins", "🐧", 2000.0, 7.0, 25.0),
    ("Singes", "🐒", 2500.0, 8.0, 25.0),
    ("Zèbres", "🦓", 3000.0, 8.0, 35.0),
    ("Girafes", "🦒", 5000.0, 11.0, 50.0),
    ("Lions", "🦁", 7000.0, 14.0, 80.0),
    ("Éléphants", "🐘", 9000.0, 16.0, 120.0),
    ("Pandas", "🐼", 14000.0, 22.0, 150.0),
];

pub struct Zoo {
    enclos: [Option<usize>; 8],
    argent: f32,
    billet: f32,
    soigneurs: u32,
    proprete: f32,
    jour: u32,
    minuterie: f32,
    visiteurs: u32,
    total: i64,
    achat: Option<usize>,
    promeneurs: Vec<(f32, f32, f32)>,
    bilan: String,
}

impl Zoo {
    pub fn new() -> Self {
        Zoo { enclos: [None; 8], argent: 3000.0, billet: 12.0, soigneurs: 1, proprete: 1.0, jour: 1, minuterie: 8.0, visiteurs: 0, total: 0, achat: None, promeneurs: vec![], bilan: "Achète tes premiers animaux".into() }
    }
    fn enclos_pos(i: usize) -> (f32, f32) {
        (20.0 + (i % 4) as f32 * 112.0, 40.0 + (i / 4) as f32 * 170.0)
    }
}

impl Jeu for Zoo {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        for p in &mut self.promeneurs {
            p.0 += p.2 * dt;
        }
        self.promeneurs.retain(|p| p.0 > -10.0 && p.0 < 470.0);
        if rnd() < self.visiteurs as f32 * dt * 0.02 {
            let droite = rnd() < 0.5;
            self.promeneurs.push((if droite { 0.0 } else { 460.0 }, entre(195.0, 205.0), if droite { 30.0 } else { -30.0 }));
        }
        if self.minuterie <= 0.0 {
            self.minuterie = 8.0;
            self.jour += 1;
            let attrait: f32 = self.enclos.iter().flatten().map(|&a| ANIMAUX[a].3).sum();
            let prix = (20.0 / self.billet).clamp(0.2, 2.0);
            self.visiteurs = (attrait * 6.0 * self.proprete * prix * entre(0.8, 1.2)) as u32;
            let recette = self.visiteurs as f32 * self.billet;
            let nourriture: f32 = self.enclos.iter().flatten().map(|&a| ANIMAUX[a].4).sum();
            let salaires = self.soigneurs as f32 * 90.0;
            self.argent += recette - nourriture - salaires;
            self.total += self.visiteurs as i64;
            self.proprete = (self.proprete - self.visiteurs as f32 * 0.003 + self.soigneurs as f32 * 0.12).clamp(0.2, 1.0);
            self.bilan = format!("Jour {} : {} visiteurs, +{} billets, -{} nourriture et salaires", self.jour, self.visiteurs, euros(recette), euros(nourriture + salaires));
        }
        if appui(e, 480.0, 300.0, 36.0, 28.0) {
            self.billet = (self.billet - 1.0).max(1.0);
        }
        if appui(e, 594.0, 300.0, 36.0, 28.0) {
            self.billet += 1.0;
        }
        if appui(e, 480.0, 336.0, 72.0, 28.0) && self.soigneurs > 0 {
            self.soigneurs -= 1;
        }
        if appui(e, 558.0, 336.0, 72.0, 28.0) {
            self.soigneurs += 1;
        }
        for a in 0..ANIMAUX.len() {
            if appui(e, 480.0, 26.0 + a as f32 * 26.0, 150.0, 24.0) {
                self.achat = if self.achat == Some(a) { None } else { Some(a) };
            }
        }
        for i in 0..8 {
            let (x, y) = Self::enclos_pos(i);
            if appui(e, x, y, 104.0, 140.0) {
                if let Some(a) = self.achat {
                    if self.argent >= ANIMAUX[a].2 {
                        if let Some(ancien) = self.enclos[i] {
                            self.argent += ANIMAUX[ancien].2 * 0.5;
                        }
                        self.enclos[i] = Some(a);
                        self.argent -= ANIMAUX[a].2;
                        self.achat = None;
                    } else {
                        self.bilan = "Pas assez d'argent".into();
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 180, 100));
        t.rect(0.0, 185.0, 470.0, 30.0, rgb(220, 200, 160));
        for i in 0..8 {
            let (x, y) = Self::enclos_pos(i);
            t.rect_rond(x, y, 104.0, 140.0, 6.0, rgb(150, 200, 120));
            t.cadre(x, y, 104.0, 140.0, 3.0, rgb(140, 100, 60));
            match self.enclos[i] {
                Some(a) => {
                    let (n, d, ..) = ANIMAUX[a];
                    t.texte(x + 52.0, y + 60.0, d, 46.0, Color32::WHITE);
                    t.texte(x + 52.0, y + 120.0, n, 12.0, gris(30));
                }
                None => t.texte(x + 52.0, y + 70.0, if self.achat.is_some() { "Clique ici" } else { "vide" }, 12.0, gris(80)),
            }
        }
        for &(x, y, _) in &self.promeneurs {
            t.rond(x, y - 5.0, 3.0, rgb(250, 210, 170));
            t.rect(x - 2.5, y - 2.0, 5.0, 8.0, rgb(60, 90, 200));
        }
        t.rect(470.0, 0.0, 170.0, H, rgb(40, 50, 45));
        t.texte(555.0, 12.0, "Acheter (clique puis un enclos)", 10.0, Color32::WHITE);
        for (a, &(n, d, prix, ..)) in ANIMAUX.iter().enumerate() {
            let y = 26.0 + a as f32 * 26.0;
            t.rect_rond(480.0, y, 150.0, 24.0, 4.0, if self.achat == Some(a) { rgb(240, 170, 60) } else if self.argent >= prix { rgb(70, 100, 80) } else { rgb(70, 70, 70) });
            t.texte_g(484.0, y + 12.0, &format!("{d} {n}"), 11.0, Color32::WHITE);
            t.texte_g(578.0, y + 12.0, &euros(prix), 10.0, rgb(255, 230, 150));
        }
        bouton(t, 480.0, 300.0, 36.0, 28.0, "−", true);
        t.texte(555.0, 314.0, &format!("billet {}", euros(self.billet)), 11.0, Color32::WHITE);
        bouton(t, 594.0, 300.0, 36.0, 28.0, "+", true);
        bouton(t, 480.0, 336.0, 72.0, 28.0, "− soigneur", true);
        bouton(t, 558.0, 336.0, 72.0, 28.0, "+ soigneur", true);
        t.texte(555.0, 374.0, &format!("{} · {} soigneur(s)", euros(self.argent), self.soigneurs), 11.0, Color32::WHITE);
        t.texte(555.0, 390.0, &format!("Propreté {:.0} %", self.proprete * 100.0), 11.0, gris(200));
        t.rect(0.0, 380.0, 470.0, 20.0, Color32::from_black_alpha(120));
        t.texte_g(6.0, 390.0, &self.bilan, 11.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Burgers ----------------

const INGREDIENTS: [(&str, Color32); 6] = [
    ("pain", Color32::from_rgb(220, 170, 90)),
    ("steak", Color32::from_rgb(110, 60, 30)),
    ("fromage", Color32::from_rgb(250, 200, 40)),
    ("salade", Color32::from_rgb(90, 190, 70)),
    ("tomate", Color32::from_rgb(220, 50, 40)),
    ("oignon", Color32::from_rgb(230, 210, 230)),
];

struct Client {
    commande: Vec<u8>,
    patience: f32,
}

pub struct Burgers {
    clients: Vec<Client>,
    pile: Vec<u8>,
    grill: [Option<f32>; 3],
    argent: f32,
    servis: i64,
    rates: u32,
    prochain: f32,
    message: String,
    temps: f32,
}

impl Burgers {
    pub fn new() -> Self {
        Burgers { clients: vec![], pile: vec![], grill: [None; 3], argent: 0.0, servis: 0, rates: 0, prochain: 1.0, message: "Mets un steak sur le grill !".into(), temps: 0.0 }
    }
    fn nouvelle_commande(&self) -> Vec<u8> {
        let mut c = vec![0u8];
        let n = 1 + de((2 + self.servis as usize / 4).min(5));
        for k in 0..n {
            c.push(if k == 0 || rnd() < 0.3 { 1 } else { 2 + de(4) as u8 });
        }
        c.push(0);
        c
    }
}

fn dessine_burger(t: &Toile, x: f32, y: f32, pile: &[u8], w: f32) {
    for (k, &i) in pile.iter().enumerate() {
        let yy = y - k as f32 * w * 0.16;
        let c = INGREDIENTS[i as usize].1;
        match i {
            0 if k > 0 => t.rect_rond(x - w / 2.0, yy - w * 0.12, w, w * 0.22, w * 0.11, c),
            0 => t.rect_rond(x - w / 2.0, yy - w * 0.06, w, w * 0.14, w * 0.05, c),
            3 => t.rect_rond(x - w * 0.55, yy - w * 0.05, w * 1.1, w * 0.1, w * 0.05, c),
            _ => t.rect_rond(x - w * 0.48, yy - w * 0.07, w * 0.96, w * 0.14, w * 0.04, c),
        }
    }
}

impl Jeu for Burgers {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        for g in self.grill.iter_mut().flatten() {
            *g += dt;
        }
        self.prochain -= dt;
        if self.prochain <= 0.0 && self.clients.len() < 3 {
            let c = self.nouvelle_commande();
            self.clients.push(Client { commande: c, patience: 1.0 });
            self.prochain = entre(6.0, 12.0) - (self.servis as f32 * 0.1).min(4.0);
        }
        for c in &mut self.clients {
            c.patience -= dt / 45.0;
        }
        let avant = self.clients.len();
        self.clients.retain(|c| c.patience > 0.0);
        if self.clients.len() < avant {
            self.rates += 1;
            self.message = "Un client est parti, fâché !".into();
        }
        // ingrédients
        for i in 0..6 {
            if appui(e, 20.0 + i as f32 * 76.0, 340.0, 70.0, 48.0) {
                if i == 1 {
                    if let Some(g) = self.grill.iter_mut().find(|g| g.is_none()) {
                        *g = Some(0.0);
                    } else {
                        self.message = "Le grill est plein".into();
                    }
                } else if self.pile.len() < 10 {
                    self.pile.push(i as u8);
                }
            }
        }
        for k in 0..3 {
            if appui(e, 480.0, 180.0 + k as f32 * 50.0, 140.0, 44.0) {
                if let Some(g) = self.grill[k] {
                    self.grill[k] = None;
                    if g < 4.0 {
                        self.message = "Pas assez cuit, jeté !".into();
                    } else if g > 9.0 {
                        self.message = "Brûlé, jeté !".into();
                    } else {
                        self.pile.push(1);
                    }
                }
            }
        }
        if appui(e, 480.0, 340.0, 70.0, 48.0) {
            self.pile.clear();
        }
        if appui(e, 556.0, 340.0, 70.0, 48.0) && !self.pile.is_empty() {
            if let Some(i) = self.clients.iter().position(|c| c.commande == self.pile) {
                let c = self.clients.remove(i);
                let pourboire = (c.patience * 5.0).round();
                let prix = 4.0 + c.commande.len() as f32;
                self.argent += prix + pourboire;
                self.servis += 1;
                self.message = format!("Servi ! +{} (pourboire {})", euros(prix), euros(pourboire));
            } else {
                self.message = "Personne n'a commandé ce burger".into();
            }
            self.pile.clear();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 230, 200));
        t.rect(0.0, 150.0, L, 10.0, rgb(180, 60, 50));
        for (i, c) in self.clients.iter().enumerate() {
            let x = 80.0 + i as f32 * 140.0;
            t.rond(x, 40.0, 18.0, rgb(250, 210, 170));
            t.rect_rond(x - 20.0, 58.0, 40.0, 40.0, 8.0, [rgb(70, 120, 220), rgb(200, 80, 160), rgb(80, 170, 90)][i]);
            t.rect_rond(x + 26.0, 10.0, 80.0, 130.0, 6.0, Color32::WHITE);
            dessine_burger(t, x + 66.0, 120.0, &c.commande, 50.0);
            t.jauge(x - 20.0, 104.0, 40.0, 6.0, c.patience, if c.patience < 0.3 { rgb(230, 60, 50) } else { rgb(90, 190, 90) });
        }
        // la planche
        t.rect_rond(150.0, 300.0, 200.0, 16.0, 4.0, rgb(170, 120, 70));
        dessine_burger(t, 250.0, 290.0, &self.pile, 110.0);
        // le grill
        t.rect_rond(470.0, 170.0, 160.0, 160.0, 8.0, gris(60));
        for k in 0..3 {
            let y = 180.0 + k as f32 * 50.0;
            t.rect_rond(480.0, y, 140.0, 44.0, 4.0, gris(40));
            if let Some(g) = self.grill[k] {
                let c = if g < 4.0 { rgb(220, 120, 120) } else if g < 9.0 { rgb(120, 65, 30) } else { gris(20) };
                t.rect_rond(500.0, y + 8.0, 100.0, 28.0, 12.0, c);
                t.texte(550.0, y + 22.0, if g < 4.0 { "cuit…" } else if g < 9.0 { "prêt !" } else { "brûlé" }, 11.0, Color32::WHITE);
            }
        }
        for (i, (n, c)) in INGREDIENTS.iter().enumerate() {
            let x = 20.0 + i as f32 * 76.0;
            t.rect_rond(x, 340.0, 70.0, 48.0, 8.0, *c);
            t.texte(x + 35.0, 364.0, if i == 1 { "steak→grill" } else { n }, 11.0, if i == 5 || i == 2 { gris(30) } else { Color32::WHITE });
        }
        bouton(t, 480.0, 340.0, 70.0, 48.0, "🗑 Jeter", true);
        bouton(t, 556.0, 340.0, 70.0, 48.0, "🍔 Servir", true);
        t.texte_g(10.0, 170.0, &format!("{} · {} servis · {} partis", euros(self.argent), self.servis, self.rates), 13.0, gris(40));
        t.texte_g(10.0, 190.0, &self.message, 12.0, rgb(150, 60, 40));
    }
    fn score(&self) -> i64 {
        self.argent as i64
    }
    fn fini(&self) -> bool {
        self.rates >= 5
    }
}

// ---------------- Boulangerie ----------------

const PRODUITS: [(&str, f32, f32, Color32); 4] = [
    // nom, prix, cuisson (s), couleur dorée
    ("baguette", 1.2, 6.0, Color32::from_rgb(220, 160, 70)),
    ("croissant", 1.4, 5.0, Color32::from_rgb(230, 170, 60)),
    ("pain au chocolat", 1.5, 5.0, Color32::from_rgb(210, 150, 60)),
    ("brioche", 2.5, 8.0, Color32::from_rgb(240, 180, 80)),
];

pub struct Boulangerie {
    choix: usize,
    petrir: f32,
    four: [Option<(usize, f32)>; 3],
    stock: [u32; 4],
    farine: u32,
    argent: f32,
    clients: Vec<(usize, f32)>,
    prochain: f32,
    message: String,
    vendus: i64,
}

impl Boulangerie {
    pub fn new() -> Self {
        Boulangerie { choix: 0, petrir: 0.0, four: [None; 3], stock: [0; 4], farine: 10, argent: 20.0, clients: vec![], prochain: 3.0, message: "Pétris ta première pâte !".into(), vendus: 0 }
    }
}

impl Jeu for Boulangerie {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.petrir = (self.petrir - dt * 0.15).max(0.0);
        for f in self.four.iter_mut().flatten() {
            f.1 += dt;
        }
        self.prochain -= dt;
        if self.prochain <= 0.0 && self.clients.len() < 4 {
            self.clients.push((de(4), 1.0));
            self.prochain = entre(3.0, 7.0);
        }
        for c in &mut self.clients {
            c.1 -= dt / 30.0;
        }
        self.clients.retain(|c| c.1 > 0.0);
        for k in 0..4 {
            if appui(e, 20.0 + k as f32 * 105.0, 210.0, 100.0, 30.0) {
                self.choix = k;
                self.petrir = 0.0;
            }
        }
        if appui(e, 20.0, 250.0, 200.0, 100.0) {
            if self.farine == 0 {
                self.message = "Plus de farine ! Achètes-en".into();
            } else {
                self.petrir += 0.08;
                if self.petrir >= 1.0 {
                    if let Some(f) = self.four.iter_mut().find(|f| f.is_none()) {
                        *f = Some((self.choix, 0.0));
                        self.farine -= 1;
                        self.petrir = 0.0;
                        self.message = format!("{} au four !", PRODUITS[self.choix].0);
                    } else {
                        self.petrir = 1.0;
                        self.message = "Le four est plein".into();
                    }
                }
            }
        }
        for k in 0..3 {
            if appui(e, 250.0 + k as f32 * 80.0, 270.0, 74.0, 74.0) {
                if let Some((p, c)) = self.four[k] {
                    let cuisson = PRODUITS[p].2;
                    self.four[k] = None;
                    if c < cuisson * 0.85 {
                        self.message = "Pas assez cuit, à jeter".into();
                    } else if c > cuisson * 1.3 {
                        self.message = "Brûlé ! À jeter".into();
                    } else {
                        self.stock[p] += 4;
                        self.message = format!("4 {} dorés !", PRODUITS[p].0);
                    }
                }
            }
        }
        if appui(e, 500.0, 350.0, 130.0, 36.0) && self.argent >= 6.0 {
            self.argent -= 6.0;
            self.farine += 5;
        }
        for i in 0..self.clients.len() {
            if appui(e, 20.0 + i as f32 * 150.0, 20.0, 140.0, 150.0) {
                let p = self.clients[i].0;
                if self.stock[p] > 0 {
                    self.stock[p] -= 1;
                    self.argent += PRODUITS[p].1;
                    self.vendus += 1;
                    self.clients.remove(i);
                    self.message = "Merci, bonne journée !".into();
                } else {
                    self.message = format!("Il n'y a plus de {}", PRODUITS[p].0);
                }
                return;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(245, 225, 200));
        t.rect(0.0, 180.0, L, 20.0, rgb(150, 100, 60));
        for (i, &(p, pat)) in self.clients.iter().enumerate() {
            let x = 20.0 + i as f32 * 150.0;
            t.rect_rond(x, 20.0, 140.0, 150.0, 8.0, Color32::from_white_alpha(120));
            t.rond(x + 40.0, 70.0, 22.0, rgb(250, 210, 170));
            t.rect_rond(x + 18.0, 94.0, 44.0, 60.0, 10.0, [rgb(70, 120, 220), rgb(200, 80, 160), rgb(80, 170, 90), rgb(220, 150, 60)][i % 4]);
            t.rect_rond(x + 70.0, 40.0, 66.0, 50.0, 6.0, Color32::WHITE);
            t.texte(x + 103.0, 65.0, PRODUITS[p].0, 10.0, gris(30));
            t.jauge(x + 10.0, 158.0, 120.0, 6.0, pat, rgb(90, 190, 90));
        }
        for (k, &(n, prix, _, c)) in PRODUITS.iter().enumerate() {
            let x = 20.0 + k as f32 * 105.0;
            t.rect_rond(x, 210.0, 100.0, 30.0, 6.0, if self.choix == k { c } else { rgb(200, 180, 150) });
            t.texte(x + 50.0, 225.0, &format!("{n} {}", euros(prix * 10.0).replace(" €", "")), 10.0, gris(30));
        }
        t.rect_rond(20.0, 250.0, 200.0, 100.0, 12.0, rgb(240, 235, 220));
        t.rond(120.0, 300.0, 30.0 + self.petrir * 15.0 + (self.petrir * 30.0).sin() * 3.0, rgb(250, 240, 210));
        t.texte(120.0, 262.0, "Clique vite pour pétrir", 11.0, gris(60));
        t.jauge(30.0, 336.0, 180.0, 8.0, self.petrir, rgb(220, 160, 70));
        t.rect_rond(240.0, 255.0, 250.0, 100.0, 8.0, gris(70));
        for k in 0..3 {
            let x = 250.0 + k as f32 * 80.0;
            t.rect_rond(x, 270.0, 74.0, 74.0, 6.0, rgb(60, 30, 20));
            if let Some((p, c)) = self.four[k] {
                let r = (c / PRODUITS[p].2).min(1.6);
                let col = if r < 0.85 { rgb(245, 230, 190) } else if r <= 1.3 { PRODUITS[p].3 } else { rgb(60, 40, 20) };
                t.rect_rond(x + 10.0, 295.0, 54.0, 24.0, 10.0, col);
                t.jauge(x + 6.0, 332.0, 62.0, 6.0, r / 1.3, if r < 0.85 { rgb(200, 200, 200) } else if r <= 1.3 { rgb(90, 200, 90) } else { rgb(220, 60, 40) });
            }
        }
        t.texte(365.0, 264.0, "Four : clique pour sortir", 10.0, Color32::WHITE);
        let st = PRODUITS.iter().zip(self.stock.iter()).map(|(p, s)| format!("{} {}", s, p.0)).collect::<Vec<_>>().join(" · ");
        t.texte_g(10.0, 368.0, &format!("Vitrine : {st}"), 11.0, gris(40));
        t.texte_g(10.0, 386.0, &format!("{} · farine {} sacs · {}", euros(self.argent), self.farine, self.message), 11.0, gris(40));
        bouton(t, 500.0, 350.0, 130.0, 36.0, "Farine ×5 (6 €)", self.argent >= 6.0);
    }
    fn score(&self) -> i64 {
        self.vendus
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Club de foot ----------------

const PRENOMS_FOOT: [&str; 24] = ["Lucas", "Hugo", "Nathan", "Yanis", "Mamadou", "Enzo", "Karim", "Théo", "Moussa", "Léo", "Adam", "Rayan", "Tom", "Ilyes", "Noah", "Sacha", "Jules", "Kylian", "Aaron", "Bilal", "Matteo", "Ousmane", "Paul", "Diego"];
const NOMS_FOOT: [&str; 20] = ["Martin", "Diallo", "Bernard", "Petit", "Traoré", "Moreau", "Silva", "Lefèvre", "Benali", "Garcia", "Roux", "Fofana", "Lambert", "Mendy", "Girard", "Costa", "Perrin", "Camara", "Blanc", "Sow"];
const CLUBS: [&str; 8] = ["Mon club", "Olympique du Lac", "AS Montagne", "FC Rivière", "Racing Forêt", "Stade des Dunes", "US Volcan", "Sporting Prairie"];

#[derive(Clone)]
struct Joueur {
    nom: String,
    note: u32,
    prix: f32,
}

fn joueur_au_hasard(niveau: u32) -> Joueur {
    let note = (niveau as f32 + entre(-12.0, 12.0)).clamp(40.0, 95.0) as u32;
    Joueur { nom: format!("{} {}", PRENOMS_FOOT[de(24)], NOMS_FOOT[de(20)]), note, prix: ((note as f32 - 35.0).powi(2) * 400.0).round() }
}

pub struct ClubFoot {
    effectif: Vec<Joueur>,
    marche: Vec<Joueur>,
    forces: [f32; 8],
    points: [u32; 8],
    buts: [(u32, u32); 8],
    journee: usize,
    calendrier: Vec<Vec<(usize, usize)>>,
    budget: f32,
    dernier: Vec<String>,
    saison: u32,
    trophees: i64,
    onglet: u8,
}

fn calendrier() -> Vec<Vec<(usize, usize)>> {
    // tournoi « à la ronde » : chaque équipe rencontre les autres, aller et retour
    let mut t: Vec<usize> = (0..8).collect();
    let mut tours = vec![];
    for _ in 0..7 {
        tours.push((0..4).map(|i| (t[i], t[7 - i])).collect::<Vec<_>>());
        let dernier = t.pop().unwrap();
        t.insert(1, dernier);
    }
    let retour: Vec<Vec<(usize, usize)>> = tours.iter().map(|r| r.iter().map(|&(a, b)| (b, a)).collect()).collect();
    tours.extend(retour);
    tours
}

impl ClubFoot {
    pub fn new() -> Self {
        let mut c = ClubFoot { effectif: (0..16).map(|_| joueur_au_hasard(60)).collect(), marche: vec![], forces: [0.0; 8], points: [0; 8], buts: [(0, 0); 8], journee: 0, calendrier: calendrier(), budget: 2_000_000.0, dernier: vec![], saison: 1, trophees: 0, onglet: 0 };
        for k in 1..8 {
            c.forces[k] = entre(52.0, 72.0);
        }
        c.renouveler_marche();
        c
    }
    fn renouveler_marche(&mut self) {
        self.marche = (0..6).map(|_| joueur_au_hasard(62 + self.saison * 2)).collect();
    }
    fn force(&self) -> f32 {
        let mut n: Vec<u32> = self.effectif.iter().map(|j| j.note).collect();
        n.sort_unstable_by(|a, b| b.cmp(a));
        n.iter().take(11).sum::<u32>() as f32 / 11.0
    }
    fn classement(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..8).collect();
        v.sort_by_key(|&k| (std::cmp::Reverse(self.points[k]), std::cmp::Reverse(self.buts[k].0 as i32 - self.buts[k].1 as i32)));
        v
    }
}

fn buts(attaque: f32, defense: f32) -> u32 {
    let moyenne = (1.3 + (attaque - defense) * 0.06).max(0.2);
    // tirage de Poisson
    let l = (-moyenne).exp();
    let (mut k, mut p) = (0, 1.0);
    loop {
        p *= rnd();
        if p < l || k > 8 {
            return k;
        }
        k += 1;
    }
}

impl Jeu for ClubFoot {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        for k in 0..3 {
            if appui(e, 10.0 + k as f32 * 110.0, 8.0, 104.0, 26.0) {
                self.onglet = k as u8;
            }
        }
        if appui(e, 470.0, 350.0, 160.0, 40.0) {
            if self.journee >= self.calendrier.len() {
                // nouvelle saison
                let rang = self.classement().iter().position(|&k| k == 0).unwrap();
                if rang == 0 {
                    self.trophees += 1;
                }
                self.budget += (8 - rang) as f32 * 400_000.0;
                self.points = [0; 8];
                self.buts = [(0, 0); 8];
                self.journee = 0;
                self.saison += 1;
                for k in 1..8 {
                    self.forces[k] = (self.forces[k] + entre(-3.0, 5.0)).clamp(50.0, 85.0);
                }
                for j in &mut self.effectif {
                    j.note = (j.note as f32 + entre(-3.0, 4.0)).clamp(40.0, 95.0) as u32;
                }
                self.renouveler_marche();
                self.dernier = vec![format!("Saison {} : tu as fini {}e", self.saison - 1, rang + 1)];
                return;
            }
            self.forces[0] = self.force();
            self.dernier.clear();
            for &(a, b) in &self.calendrier[self.journee].clone() {
                let (ba, bb) = (buts(self.forces[a] + 3.0, self.forces[b]), buts(self.forces[b], self.forces[a] + 3.0));
                self.buts[a].0 += ba;
                self.buts[a].1 += bb;
                self.buts[b].0 += bb;
                self.buts[b].1 += ba;
                if ba > bb {
                    self.points[a] += 3;
                } else if bb > ba {
                    self.points[b] += 3;
                } else {
                    self.points[a] += 1;
                    self.points[b] += 1;
                }
                self.dernier.push(format!("{} {} - {} {}", CLUBS[a], ba, bb, CLUBS[b]));
                if a == 0 || b == 0 {
                    self.budget += 150_000.0;
                }
            }
            self.budget -= self.effectif.iter().map(|j| j.prix * 0.01).sum::<f32>();
            self.journee += 1;
            if self.journee % 4 == 0 {
                self.renouveler_marche();
            }
        }
        if self.onglet == 1 {
            for i in 0..self.effectif.len() {
                if appui(e, 260.0, 44.0 + i as f32 * 19.0, 60.0, 17.0) && self.effectif.len() > 11 {
                    let j = self.effectif.remove(i);
                    self.budget += j.prix * 0.8;
                    return;
                }
            }
        }
        if self.onglet == 2 {
            for i in 0..self.marche.len() {
                if appui(e, 330.0, 50.0 + i as f32 * 40.0, 100.0, 32.0) && self.budget >= self.marche[i].prix && self.effectif.len() < 18 {
                    let j = self.marche.remove(i);
                    self.budget -= j.prix;
                    self.effectif.push(j);
                    return;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 90, 50));
        for (k, n) in ["🏆 Classement", "👕 Mon équipe", "💸 Transferts"].iter().enumerate() {
            bouton(t, 10.0 + k as f32 * 110.0, 8.0, 104.0, 26.0, n, self.onglet == k as u8);
        }
        match self.onglet {
            0 => {
                for (r, &k) in self.classement().iter().enumerate() {
                    let y = 50.0 + r as f32 * 24.0;
                    let c = if k == 0 { rgb(255, 230, 120) } else { Color32::WHITE };
                    t.texte_g(20.0, y, &format!("{}. {}", r + 1, CLUBS[k]), 14.0, c);
                    t.texte_g(240.0, y, &format!("{} pts", self.points[k]), 14.0, c);
                    t.texte_g(310.0, y, &format!("{}-{}", self.buts[k].0, self.buts[k].1), 12.0, gris(200));
                }
                for (i, l) in self.dernier.iter().enumerate() {
                    t.texte_g(20.0, 260.0 + i as f32 * 20.0, l, 13.0, if l.contains("Mon club") { rgb(255, 230, 120) } else { gris(220) });
                }
            }
            1 => {
                let mut v: Vec<&Joueur> = self.effectif.iter().collect();
                v.sort_by_key(|j| std::cmp::Reverse(j.note));
                for (i, j) in self.effectif.iter().enumerate() {
                    let y = 44.0 + i as f32 * 19.0;
                    let titulaire = v.iter().take(11).any(|x| std::ptr::eq(*x, j));
                    t.texte_g(20.0, y + 8.0, &format!("{} {}", if titulaire { "⭐" } else { "  " }, j.nom), 12.0, Color32::WHITE);
                    t.texte_g(200.0, y + 8.0, &j.note.to_string(), 12.0, rgb(255, 230, 120));
                    t.rect_rond(260.0, y, 60.0, 17.0, 4.0, rgb(150, 70, 60));
                    t.texte(290.0, y + 8.0, "Vendre", 10.0, Color32::WHITE);
                }
            }
            _ => {
                for (i, j) in self.marche.iter().enumerate() {
                    let y = 50.0 + i as f32 * 40.0;
                    t.texte_g(20.0, y + 10.0, &j.nom, 14.0, Color32::WHITE);
                    t.texte_g(200.0, y + 10.0, &format!("note {}", j.note), 12.0, rgb(255, 230, 120));
                    t.texte_g(200.0, y + 25.0, &euros(j.prix), 11.0, gris(220));
                    bouton(t, 330.0, 50.0 + i as f32 * 40.0, 100.0, 32.0, "Acheter", self.budget >= j.prix);
                }
            }
        }
        t.rect(450.0, 0.0, 190.0, H, Color32::from_black_alpha(80));
        t.texte(545.0, 60.0, &format!("Saison {}", self.saison), 18.0, Color32::WHITE);
        t.texte(545.0, 90.0, &format!("Journée {} / 14", self.journee.min(14)), 14.0, gris(220));
        t.texte(545.0, 130.0, &format!("Force de l'équipe : {:.0}", self.force()), 14.0, rgb(255, 230, 120));
        t.texte(545.0, 160.0, &format!("Budget : {}", euros(self.budget)), 13.0, Color32::WHITE);
        t.texte(545.0, 190.0, &format!("🏆 × {}", self.trophees), 18.0, rgb(255, 215, 0));
        bouton(t, 470.0, 350.0, 160.0, 40.0, if self.journee >= 14 { "Nouvelle saison" } else { "⚽ Jouer la journée" }, true);
    }
    fn score(&self) -> i64 {
        self.trophees * 100 + self.points[0] as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Grue de chantier ----------------

pub struct Grue {
    chariot: f32,
    cable: f32,
    angle: f32,
    vitesse_angle: f32,
    tient: bool,
    poutres: Vec<(f32, f32)>,
    cadres: Vec<(f32, f32, bool)>,
    posees: i64,
    precision: f32,
    message: String,
    vx: f32,
}

impl Grue {
    pub fn new() -> Self {
        let mut g = Grue { chariot: 200.0, cable: 120.0, angle: 0.0, vitesse_angle: 0.0, tient: false, poutres: vec![], cadres: vec![], posees: 0, precision: 0.0, message: "Va chercher une poutre en bas à gauche".into(), vx: 0.0 };
        g.etage();
        g
    }
    fn etage(&mut self) {
        let base = 360.0 - (self.posees / 3) as f32 * 0.0;
        let etage = self.cadres.len() / 3;
        let y = base - (etage as f32 + 1.0) * 16.0;
        for k in 0..3 {
            self.cadres.push((400.0 + k as f32 * 64.0, y, false));
        }
        self.poutres = (0..3).map(|k| (60.0 + k as f32 * 10.0, 352.0 - k as f32 * 10.0)).collect();
    }
    fn crochet(&self) -> (f32, f32) {
        (self.chariot + self.angle.sin() * self.cable, 60.0 + self.angle.cos() * self.cable)
    }
}

impl Jeu for Grue {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let m = e.solo;
        let ancien = self.vx;
        self.vx = if m.g { -90.0 } else if m.d { 90.0 } else { 0.0 };
        self.chariot = (self.chariot + self.vx * dt).clamp(40.0, 610.0);
        if m.h {
            self.cable = (self.cable - 70.0 * dt).max(20.0);
        }
        if m.b {
            self.cable = (self.cable + 70.0 * dt).min(300.0);
        }
        // pendule : l'accélération du chariot fait balancer la charge
        let acc = (self.vx - ancien) / dt.max(0.001);
        let g = 400.0;
        self.vitesse_angle += (-(g / self.cable) * self.angle.sin() - acc / self.cable * self.angle.cos() * 0.4) * dt;
        self.vitesse_angle *= 1.0 - dt * 0.6;
        self.angle = (self.angle + self.vitesse_angle * dt).clamp(-1.0, 1.0);
        let (cx, cy) = self.crochet();
        if m.appui[4] {
            if self.tient {
                // lâcher : dans un cadre ?
                let mut ok = false;
                for c in &mut self.cadres {
                    if !c.2 && (cx - (c.0 + 30.0)).abs() < 14.0 && (cy + 10.0 - (c.1 + 6.0)).abs() < 14.0 {
                        c.2 = true;
                        ok = true;
                        let ecart = (cx - (c.0 + 30.0)).abs() + (cy + 10.0 - (c.1 + 6.0)).abs();
                        self.precision += 28.0 - ecart;
                        break;
                    }
                }
                self.tient = false;
                if ok {
                    self.posees += 1;
                    self.message = "Bien posée !".into();
                    if self.cadres.iter().all(|c| c.2) {
                        if self.cadres.len() >= 18 {
                            self.cadres.clear();
                            self.message = "Immeuble terminé ! On en commence un autre".into();
                        }
                        self.etage();
                    }
                } else {
                    self.message = "Raté : la poutre retourne au tas".into();
                    self.poutres.push((60.0, 352.0));
                }
            } else if let Some(i) = self.poutres.iter().position(|p| dist((p.0 + 30.0, p.1), (cx, cy + 10.0)) < 24.0) {
                self.poutres.remove(i);
                self.tient = true;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(170, 210, 240));
        t.rect(0.0, 360.0, L, 40.0, rgb(140, 120, 90));
        // la grue
        t.rect(20.0, 40.0, 12.0, 320.0, rgb(240, 190, 30));
        t.rect(20.0, 52.0, 600.0, 8.0, rgb(240, 190, 30));
        t.rect(-10.0, 44.0, 60.0, 20.0, gris(90));
        t.rect(self.chariot - 10.0, 56.0, 20.0, 8.0, gris(60));
        let (cx, cy) = self.crochet();
        t.trait_(self.chariot, 60.0, cx, cy, 1.5, gris(40));
        t.trait_(cx, cy, cx, cy + 8.0, 3.0, gris(40));
        if self.tient {
            t.rect(cx - 30.0, cy + 8.0, 60.0, 10.0, rgb(180, 70, 50));
        }
        for &(x, y, plein) in &self.cadres {
            if plein {
                t.rect(x, y, 60.0, 12.0, rgb(180, 70, 50));
                t.rect(x + 2.0, y + 12.0, 4.0, 4.0, gris(130));
                t.rect(x + 54.0, y + 12.0, 4.0, 4.0, gris(130));
            } else {
                t.cadre(x, y, 60.0, 12.0, 1.5, rgb(250, 250, 250));
            }
        }
        for &(x, y) in &self.poutres {
            t.rect(x, y - 5.0, 60.0, 10.0, rgb(180, 70, 50));
        }
        t.texte_g(10.0, 14.0, &format!("{} poutres posées · précision {:.0}", self.posees, self.precision), 14.0, gris(30));
        t.texte_g(10.0, 385.0, &self.message, 13.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.precision as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Station de ski ----------------

pub struct Ski {
    remontees: u32,
    pistes: [u32; 4],
    canons: u32,
    restaurant: bool,
    neige: f32,
    forfait: f32,
    argent: f32,
    jour: u32,
    minuterie: f32,
    skieurs: u32,
    meteo: &'static str,
    descente: Vec<(f32, usize, f32)>,
    total: i64,
}

impl Ski {
    pub fn new() -> Self {
        Ski { remontees: 1, pistes: [1, 0, 0, 0], canons: 0, restaurant: false, neige: 40.0, forfait: 30.0, argent: 20000.0, jour: 0, minuterie: 5.0, skieurs: 0, meteo: "☀", descente: vec![], total: 0 }
    }
    fn saison(&self) -> bool {
        self.jour % 150 < 120
    }
}

const PISTES: [(&str, Color32, f32); 4] = [("Verte", Color32::from_rgb(60, 170, 70), 4000.0), ("Bleue", Color32::from_rgb(50, 110, 230), 6000.0), ("Rouge", Color32::from_rgb(220, 50, 50), 8000.0), ("Noire", Color32::from_rgb(20, 20, 20), 12000.0)];

impl Jeu for Ski {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        for s in &mut self.descente {
            s.0 += dt * (0.15 + s.1 as f32 * 0.05);
        }
        self.descente.retain(|s| s.0 < 1.0);
        if self.saison() && rnd() < self.skieurs as f32 * dt * 0.004 {
            let p: Vec<usize> = (0..4).filter(|&k| self.pistes[k] > 0).collect();
            if !p.is_empty() {
                self.descente.push((0.0, p[de(p.len())], entre(-1.0, 1.0)));
            }
        }
        if self.minuterie <= 0.0 {
            self.minuterie = 5.0;
            self.jour += 1;
            if self.saison() {
                let r = rnd();
                self.meteo = if r < 0.3 { "❄" } else if r < 0.4 { "🌧" } else { "☀" };
                self.neige += match self.meteo {
                    "❄" => entre(10.0, 30.0),
                    "🌧" => -12.0,
                    _ => -3.0,
                } + self.canons as f32 * 2.0;
                self.neige = self.neige.clamp(0.0, 250.0);
                let capacite = self.remontees as f32 * 250.0;
                let attrait: f32 = self.pistes.iter().enumerate().map(|(k, &n)| n as f32 * (60.0 + k as f32 * 15.0)).sum::<f32>() * if self.restaurant { 1.2 } else { 1.0 };
                let neige = (self.neige / 60.0).min(1.0);
                let prix = (40.0 / self.forfait).clamp(0.2, 1.8);
                self.skieurs = (attrait.min(capacite) * neige * prix * entre(0.7, 1.2)) as u32;
                self.argent += self.skieurs as f32 * self.forfait - self.remontees as f32 * 300.0 - self.canons as f32 * 120.0;
                self.total += self.skieurs as i64;
            } else {
                self.skieurs = 0;
                self.meteo = "🌼";
                self.neige = 0.0;
                self.argent -= 150.0;
            }
        }
        let couts = [10000.0, 3000.0, 15000.0];
        if appui(e, 460.0, 20.0, 170.0, 30.0) && self.argent >= couts[0] {
            self.argent -= couts[0];
            self.remontees += 1;
        }
        if appui(e, 460.0, 56.0, 170.0, 30.0) && self.argent >= couts[1] {
            self.argent -= couts[1];
            self.canons += 1;
        }
        if appui(e, 460.0, 92.0, 170.0, 30.0) && self.argent >= couts[2] && !self.restaurant {
            self.argent -= couts[2];
            self.restaurant = true;
        }
        for k in 0..4 {
            if appui(e, 460.0, 140.0 + k as f32 * 36.0, 170.0, 30.0) && self.argent >= PISTES[k].2 {
                self.argent -= PISTES[k].2;
                self.pistes[k] += 1;
            }
        }
        if appui(e, 460.0, 300.0, 40.0, 28.0) {
            self.forfait = (self.forfait - 2.0).max(5.0);
        }
        if appui(e, 590.0, 300.0, 40.0, 28.0) {
            self.forfait += 2.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(if self.saison() { rgb(170, 210, 245) } else { rgb(150, 210, 240) });
        let sommet = (220.0, 50.0);
        let pied_g = (-20.0, 380.0);
        let pied_d = (460.0, 380.0);
        t.poly(&[sommet, pied_d, pied_g], if self.saison() { rgb(120, 130, 150) } else { rgb(90, 150, 80) });
        if self.neige > 0.0 {
            let k = (self.neige / 120.0).min(1.0);
            let bas = 100.0 + k * 270.0;
            let f = (bas - 50.0) / 330.0;
            t.poly(&[sommet, (220.0 + 240.0 * f, bas), (220.0 - 240.0 * f, bas)], Color32::WHITE);
        }
        for k in 0..self.remontees.min(5) {
            let x = 260.0 + k as f32 * 30.0;
            t.trait_(x, 370.0, x - 30.0, 90.0 + k as f32 * 10.0, 1.5, gris(40));
        }
        let mut n = 0;
        for k in 0..4 {
            for _ in 0..self.pistes[k] {
                let x0 = 60.0 + n as f32 * 34.0;
                t.ligne(&[(215.0, 70.0), (x0 + 40.0, 200.0), (x0, 300.0), (x0 + 20.0, 370.0)], 3.0, PISTES[k].1);
                n += 1;
            }
        }
        for &(p, k, d) in &self.descente {
            let x = 215.0 + (40.0 + k as f32 * 30.0 - 215.0) * p + (p * 12.0).sin() * 15.0 + d * 10.0;
            let y = 70.0 + 300.0 * p;
            t.rond(x, y, 3.0, rgb(230, 60, 60));
        }
        if self.restaurant {
            t.rect(180.0, 340.0, 50.0, 30.0, rgb(140, 90, 50));
            t.poly(&[(175.0, 340.0), (235.0, 340.0), (205.0, 320.0)], rgb(170, 50, 40));
        }
        t.rect(450.0, 0.0, 190.0, H, rgb(40, 45, 60));
        bouton(t, 460.0, 20.0, 170.0, 30.0, &format!("🚡 Remontée ({})", self.remontees), self.argent >= 10000.0);
        bouton(t, 460.0, 56.0, 170.0, 30.0, &format!("❄ Canon à neige ({})", self.canons), self.argent >= 3000.0);
        bouton(t, 460.0, 92.0, 170.0, 30.0, if self.restaurant { "🍲 Restaurant ✓" } else { "🍲 Restaurant" }, !self.restaurant && self.argent >= 15000.0);
        for (k, &(n, _, prix)) in PISTES.iter().enumerate() {
            bouton(t, 460.0, 140.0 + k as f32 * 36.0, 170.0, 30.0, &format!("Piste {n} ({}) {}", self.pistes[k], euros(prix)), self.argent >= prix);
        }
        bouton(t, 460.0, 300.0, 40.0, 28.0, "−", true);
        t.texte(545.0, 314.0, &format!("forfait {}", euros(self.forfait)), 12.0, Color32::WHITE);
        bouton(t, 590.0, 300.0, 40.0, 28.0, "+", true);
        t.texte(545.0, 350.0, &euros(self.argent), 15.0, rgb(255, 230, 150));
        t.texte(545.0, 375.0, &format!("{} {} skieurs · neige {:.0} cm", self.meteo, self.skieurs, self.neige), 11.0, Color32::WHITE);
        t.texte_g(10.0, 16.0, &format!("Jour {} · {}", self.jour, if self.saison() { "saison d'hiver" } else { "été : la station est fermée" }), 13.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Tour de contrôle ----------------

#[derive(PartialEq, Clone, Copy)]
enum EtatAvion {
    Approche,
    Atterrit(usize, f32),
    Roule(usize),
    Porte(usize, f32),
    Attend(usize),
    Decolle(usize, f32),
}

struct Avion {
    x: f32,
    y: f32,
    cap: f32,
    carburant: f32,
    etat: EtatAvion,
    nom: String,
}

pub struct Aeroport {
    avions: Vec<Avion>,
    choisi: Option<usize>,
    prochain: f32,
    mouvements: i64,
    fin: Option<String>,
}

const PISTES_AERO: [(f32, f32, f32, f32); 2] = [(80.0, 150.0, 420.0, 150.0), (80.0, 250.0, 420.0, 250.0)];
const PORTES: [(f32, f32); 5] = [(130.0, 340.0), (190.0, 340.0), (250.0, 340.0), (310.0, 340.0), (370.0, 340.0)];

impl Aeroport {
    pub fn new() -> Self {
        Aeroport { avions: vec![], choisi: None, prochain: 1.0, mouvements: 0, fin: None }
    }
    fn piste_occupee(&self, p: usize) -> bool {
        self.avions.iter().any(|a| matches!(a.etat, EtatAvion::Atterrit(q, _) | EtatAvion::Decolle(q, _) if q == p))
    }
    fn pos_avion(a: &Avion) -> (f32, f32) {
        match a.etat {
            EtatAvion::Approche => (a.x, a.y),
            EtatAvion::Atterrit(p, k) | EtatAvion::Decolle(p, k) => {
                let (x1, y1, x2, y2) = PISTES_AERO[p];
                (x1 + (x2 - x1) * k, y1 + (y2 - y1) * k)
            }
            EtatAvion::Roule(_) => (a.x, a.y),
            EtatAvion::Porte(g, _) | EtatAvion::Attend(g) => PORTES[g],
        }
    }
}

impl Jeu for Aeroport {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin.is_some() {
            return;
        }
        self.prochain -= dt;
        let en_vol = self.avions.iter().filter(|a| a.etat == EtatAvion::Approche).count();
        if self.prochain <= 0.0 && en_vol < 5 {
            let a = rnd() * std::f32::consts::TAU;
            let compagnies = ["AF", "LH", "BA", "IB", "KL", "EZ", "TO", "AZ"];
            self.avions.push(Avion { x: 250.0 + a.cos() * 300.0, y: 200.0 + a.sin() * 260.0, cap: 0.0, carburant: entre(50.0, 80.0), etat: EtatAvion::Approche, nom: format!("{}{}", compagnies[de(8)], 100 + de(900)) });
            self.prochain = (entre(8.0, 14.0) - self.mouvements as f32 * 0.1).max(4.0);
        }
        let mut portes_prises: Vec<usize> = self.avions.iter().filter_map(|a| match a.etat {
            EtatAvion::Porte(g, _) | EtatAvion::Attend(g) | EtatAvion::Roule(g) => Some(g),
            _ => None,
        }).collect();
        for i in 0..self.avions.len() {
            let a = &mut self.avions[i];
            match a.etat {
                EtatAvion::Approche => {
                    // tourne autour de l'aéroport
                    a.cap += dt * 0.4;
                    let (cx, cy) = (250.0, 200.0);
                    let d = dist((a.x, a.y), (cx, cy));
                    let r = d.max(140.0) - dt * 10.0;
                    let ang = (a.y - cy).atan2(a.x - cx) + dt * 30.0 / r;
                    a.x = cx + ang.cos() * r.max(150.0);
                    a.y = cy + ang.sin() * r.max(150.0) * 0.9;
                    a.carburant -= dt;
                    if a.carburant <= 0.0 {
                        self.fin = Some(format!("{} n'a plus de carburant !", a.nom));
                    }
                }
                EtatAvion::Atterrit(p, k) => {
                    let k = k + dt / 5.0;
                    if k >= 1.0 {
                        let libre = (0..5).find(|g| !portes_prises.contains(g));
                        match libre {
                            Some(g) => {
                                portes_prises.push(g);
                                a.etat = EtatAvion::Roule(g);
                                a.x = PISTES_AERO[p].2;
                                a.y = PISTES_AERO[p].3;
                            }
                            None => a.etat = EtatAvion::Atterrit(p, 1.0),
                        }
                    } else {
                        a.etat = EtatAvion::Atterrit(p, k);
                    }
                }
                EtatAvion::Roule(g) => {
                    let (gx, gy) = PORTES[g];
                    let (dx, dy) = (gx - a.x, gy - a.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 3.0 {
                        a.etat = EtatAvion::Porte(g, 0.0);
                        self.mouvements += 1;
                    } else {
                        a.x += dx / d * 60.0 * dt;
                        a.y += dy / d * 60.0 * dt;
                    }
                }
                EtatAvion::Porte(g, k) => {
                    a.etat = if k + dt / 10.0 >= 1.0 { EtatAvion::Attend(g) } else { EtatAvion::Porte(g, k + dt / 10.0) };
                }
                EtatAvion::Attend(_) => {}
                EtatAvion::Decolle(p, k) => {
                    a.etat = EtatAvion::Decolle(p, k + dt / 4.0);
                }
            }
        }
        let avant = self.avions.len();
        self.avions.retain(|a| !matches!(a.etat, EtatAvion::Decolle(_, k) if k >= 1.0));
        self.mouvements += (avant - self.avions.len()) as i64;
        if let Some(i) = self.choisi {
            if i >= self.avions.len() {
                self.choisi = None;
            }
        }
        if !e.clic {
            return;
        }
        let Some(s) = e.souris else { return };
        if let Some(i) = (0..self.avions.len()).find(|&i| dist((s.x, s.y), Self::pos_avion(&self.avions[i])) < 16.0) {
            self.choisi = Some(i);
            return;
        }
        if let Some(i) = self.choisi {
            for p in 0..2 {
                let (x1, y1, x2, _) = PISTES_AERO[p];
                if dans(s.x, s.y, x1, y1 - 16.0, x2 - x1, 32.0) {
                    let etat = self.avions[i].etat;
                    let occupee = self.piste_occupee(p);
                    match etat {
                        EtatAvion::Approche | EtatAvion::Attend(_) if occupee => {
                            self.fin = Some(format!("Deux avions sur la piste {} : accident !", p + 1));
                        }
                        EtatAvion::Approche => self.avions[i].etat = EtatAvion::Atterrit(p, 0.0),
                        EtatAvion::Attend(_) => self.avions[i].etat = EtatAvion::Decolle(p, 0.0),
                        _ => {}
                    }
                    self.choisi = None;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(90, 140, 80));
        for (p, &(x1, y1, x2, _)) in PISTES_AERO.iter().enumerate() {
            t.rect(x1, y1 - 14.0, x2 - x1, 28.0, gris(70));
            for k in 0..10 {
                t.rect(x1 + 10.0 + k as f32 * 34.0, y1 - 1.0, 18.0, 2.0, Color32::WHITE);
            }
            t.texte(x1 - 14.0, y1, &(p + 1).to_string(), 16.0, Color32::WHITE);
            if self.piste_occupee(p) {
                t.cadre(x1, y1 - 14.0, x2 - x1, 28.0, 2.0, rgb(240, 60, 50));
            }
        }
        t.rect(100.0, 355.0, 300.0, 30.0, rgb(200, 200, 210));
        for &(x, y) in &PORTES {
            t.rect(x - 3.0, y, 6.0, 15.0, gris(120));
        }
        for (i, a) in self.avions.iter().enumerate() {
            let (x, y) = Self::pos_avion(a);
            let choisi = self.choisi == Some(i);
            let c = match a.etat {
                EtatAvion::Approche => if a.carburant < 15.0 { rgb(240, 60, 50) } else { Color32::WHITE },
                EtatAvion::Attend(_) => rgb(120, 230, 120),
                _ => rgb(230, 230, 160),
            };
            t.poly(&[(x - 10.0, y), (x + 10.0, y - 2.0), (x + 10.0, y + 2.0)], c);
            t.poly(&[(x - 2.0, y - 10.0), (x + 3.0, y), (x - 2.0, y + 10.0)], c);
            if choisi {
                t.cercle(x, y, 16.0, 2.0, rgb(255, 220, 0));
            }
            let info = match a.etat {
                EtatAvion::Approche => format!("{} ⛽{:.0}", a.nom, a.carburant),
                EtatAvion::Porte(_, k) => format!("{} {:.0}%", a.nom, k * 100.0),
                EtatAvion::Attend(_) => format!("{} prêt", a.nom),
                _ => a.nom.clone(),
            };
            t.texte(x, y - 16.0, &info, 10.0, Color32::WHITE);
        }
        t.rect(460.0, 0.0, 180.0, H, rgb(30, 40, 50));
        t.texte(550.0, 30.0, &format!("{} mouvements", self.mouvements), 15.0, Color32::WHITE);
        let aide = ["Clique un avion blanc,", "puis une piste libre :", "il atterrit.", "", "Vert = embarqué, prêt :", "clique-le puis une piste", "pour qu'il décolle.", "", "Rouge = presque plus", "de carburant !"];
        for (k, l) in aide.iter().enumerate() {
            t.texte_g(470.0, 70.0 + k as f32 * 18.0, l, 12.0, gris(210));
        }
        if let Some(m) = &self.fin {
            bravo(t, &format!("{m} (R pour rejouer)"));
        }
    }
    fn score(&self) -> i64 {
        self.mouvements
    }
    fn fini(&self) -> bool {
        self.fin.is_some()
    }
}

// ---------------- Train à l'heure ----------------

const GARES: [(&str, f32); 6] = [("Lyon Part-Dieu", 0.0), ("Villefranche", 31.0), ("Mâcon", 68.0), ("Tournus", 98.0), ("Chalon-sur-Saône", 126.0), ("Dijon", 192.0)];
const LIMITES: [(f32, f32, f32); 5] = [(0.0, 5.0, 60.0), (5.0, 60.0, 160.0), (60.0, 75.0, 100.0), (75.0, 180.0, 160.0), (180.0, 192.0, 80.0)];

pub struct Train {
    km: f32,
    vitesse: f32,
    minutes: f32,
    prochaine: usize,
    horaires: Vec<f32>,
    arret: f32,
    points: i64,
    message: String,
    fin: bool,
}

impl Train {
    pub fn new() -> Self {
        let mut h = vec![0.0];
        for k in 1..GARES.len() {
            let d = GARES[k].1 - GARES[k - 1].1;
            h.push(h[k - 1] + d / 120.0 * 60.0 + 3.0);
        }
        Train { km: 0.0, vitesse: 0.0, minutes: -1.0, prochaine: 1, horaires: h, arret: 0.0, points: 0, message: "Départ de Lyon à 8h00 : accélère !".into(), fin: false }
    }
    fn limite(&self) -> f32 {
        LIMITES.iter().find(|l| self.km >= l.0 && self.km < l.1).map(|l| l.2).unwrap_or(80.0)
    }
}

fn heure_train(m: f32) -> String {
    let t = 8.0 * 60.0 + m.max(0.0);
    format!("{}h{:02}", (t / 60.0) as u32, (t % 60.0) as u32)
}

impl Jeu for Train {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin {
            return;
        }
        let dt_jeu = dt * 10.0; // 1 seconde = 10 secondes de vrai temps
        self.minutes += dt_jeu / 60.0;
        if self.arret > 0.0 {
            self.arret -= dt;
            if self.arret <= 0.0 {
                self.message = format!("Départ vers {}", GARES[self.prochaine].0);
            }
            return;
        }
        let m = e.solo;
        let acc = if m.h { 0.5 } else if m.b { -1.2 } else { -0.03 }; // m/s²
        self.vitesse = (self.vitesse + acc * dt_jeu * 3.6).clamp(0.0, 200.0);
        self.km += self.vitesse / 3600.0 * dt_jeu;
        if self.vitesse > self.limite() + 5.0 && rnd() < dt {
            self.points -= 2;
            self.message = format!("Trop vite ! Limite {:.0} km/h", self.limite());
        }
        let gare = GARES[self.prochaine].1;
        if self.km > gare + 0.3 {
            self.points -= 20;
            self.message = format!("Gare de {} ratée ! On continue.", GARES[self.prochaine].0);
            self.prochaine += 1;
        } else if self.vitesse < 0.5 && (self.km - gare).abs() < 0.15 {
            let retard = self.minutes - self.horaires[self.prochaine];
            let p = if retard.abs() < 1.0 { 30 } else if retard.abs() < 3.0 { 15 } else { 5 };
            self.points += p + ((0.15 - (self.km - gare).abs()) * 100.0) as i64;
            self.message = format!("{} : {} (+{p})", GARES[self.prochaine].0, if retard.abs() < 1.0 { "pile à l'heure !".to_string() } else if retard > 0.0 { format!("{:.0} min de retard", retard) } else { format!("{:.0} min d'avance", -retard) });
            self.vitesse = 0.0;
            self.arret = 2.0;
            self.minutes = self.minutes.max(self.horaires[self.prochaine]) + 1.0;
            self.prochaine += 1;
        }
        if self.prochaine >= GARES.len() {
            self.fin = true;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(140, 200, 240));
        // décor qui défile
        for k in 0..12 {
            let x = (k as f32 * 80.0 - self.km * 2000.0).rem_euclid(960.0) - 160.0;
            t.rond(x, 250.0, 30.0, rgb(70, 150, 70));
            t.rect(x - 4.0, 250.0, 8.0, 40.0, rgb(110, 80, 50));
        }
        t.rect(0.0, 290.0, L, 110.0, rgb(110, 170, 90));
        t.rect(0.0, 300.0, L, 8.0, gris(90));
        for k in 0..30 {
            let x = (k as f32 * 30.0 - self.km * 30000.0).rem_euclid(900.0) - 30.0;
            t.rect(x, 306.0, 6.0, 6.0, rgb(110, 80, 50));
        }
        // le quai, s'il est proche
        if self.prochaine < GARES.len() {
            let d = (GARES[self.prochaine].1 - self.km) * 1000.0; // en mètres
            let x = 200.0 + d * 1.0;
            if x < 900.0 {
                t.rect(x - 60.0, 284.0, 200.0, 12.0, gris(170));
                t.rect(x - 10.0, 240.0, 100.0, 44.0, rgb(220, 200, 170));
                t.texte(x + 40.0, 230.0, GARES[self.prochaine].0, 12.0, gris(30));
                t.trait_(x, 270.0, x, 300.0, 2.0, rgb(230, 40, 40));
            }
        }
        // le train
        t.rect_rond(60.0, 262.0, 140.0, 36.0, 10.0, rgb(200, 40, 50));
        for k in 0..4 {
            t.rect(80.0 + k as f32 * 28.0, 270.0, 18.0, 12.0, rgb(200, 230, 250));
        }
        // le tableau de bord
        t.rect(0.0, 320.0, L, 80.0, rgb(30, 35, 45));
        t.texte(90.0, 345.0, &format!("{:.0} km/h", self.vitesse), 22.0, if self.vitesse > self.limite() + 5.0 { rgb(255, 90, 80) } else { Color32::WHITE });
        t.texte(90.0, 372.0, &format!("limite {:.0}", self.limite()), 13.0, rgb(255, 200, 100));
        if self.prochaine < GARES.len() {
            t.texte(300.0, 340.0, &format!("Prochaine gare : {} dans {:.2} km", GARES[self.prochaine].0, GARES[self.prochaine].1 - self.km), 13.0, Color32::WHITE);
            t.texte(300.0, 360.0, &format!("Arrivée prévue {} · il est {}", heure_train(self.horaires[self.prochaine]), heure_train(self.minutes)), 13.0, gris(210));
        }
        t.texte(300.0, 382.0, &self.message, 12.0, rgb(255, 230, 150));
        t.texte(580.0, 350.0, &format!("{} pts", self.points), 18.0, Color32::WHITE);
        for (k, &(n, _)) in GARES.iter().enumerate() {
            t.texte_g(10.0, 14.0 + k as f32 * 15.0, &format!("{} {} {}", if k < self.prochaine { "✓" } else { "·" }, heure_train(self.horaires[k]), n), 11.0, gris(40));
        }
        if self.fin {
            bravo(t, &format!("Terminus Dijon ! {} points (R pour rejouer)", self.points));
        }
    }
    fn score(&self) -> i64 {
        self.points
    }
    fn fini(&self) -> bool {
        self.fin
    }
}

// ---------------- Colonie sur Mars ----------------

const MODULES: [(&str, f32); 6] = [("🌱 Serre", 300.0), ("☀ Panneaux solaires", 200.0), ("💧 Extracteur d'eau", 250.0), ("🫧 Générateur d'air", 250.0), ("🏠 Habitat (+4 places)", 400.0), ("⛏ Mine (+métal)", 300.0)];

pub struct Mars {
    modules: [u32; 6],
    colons: u32,
    air: f32,
    eau: f32,
    nourriture: f32,
    energie: f32,
    metal: f32,
    sol: u32,
    minuterie: f32,
    tempete: u32,
    message: String,
    max_colons: i64,
}

impl Mars {
    pub fn new() -> Self {
        Mars { modules: [1, 1, 1, 1, 1, 0], colons: 4, air: 50.0, eau: 50.0, nourriture: 50.0, energie: 30.0, metal: 600.0, sol: 1, minuterie: 4.0, tempete: 0, message: "Bienvenue sur Mars, sol 1".into(), max_colons: 4 }
    }
}

impl Jeu for Mars {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 4.0;
            self.sol += 1;
            if self.tempete > 0 {
                self.tempete -= 1;
            } else if rnd() < 0.06 {
                self.tempete = 3 + de(4) as u32;
                self.message = "🌪 Tempête de poussière : les panneaux produisent peu !".into();
            }
            let soleil = if self.tempete > 0 { 0.2 } else { 1.0 };
            self.energie += self.modules[1] as f32 * 12.0 * soleil - self.modules.iter().sum::<u32>() as f32 * 1.5;
            let marche = if self.energie > 0.0 { 1.0 } else { 0.3 };
            self.energie = self.energie.clamp(-50.0, 300.0);
            let c = self.colons as f32;
            self.nourriture += self.modules[0] as f32 * 8.0 * marche - c * 1.8;
            self.eau += self.modules[2] as f32 * 9.0 * marche - c * 2.0 - self.modules[0] as f32 * 1.0;
            self.air += self.modules[3] as f32 * 10.0 * marche - c * 2.2;
            self.metal += self.modules[5] as f32 * 25.0 * marche + 10.0;
            for r in [&mut self.nourriture, &mut self.eau, &mut self.air] {
                *r = r.min(400.0);
            }
            let places = 4 + self.modules[4] * 4;
            if self.air < 0.0 || self.eau < 0.0 || self.nourriture < 0.0 {
                self.colons = self.colons.saturating_sub(1);
                self.air = self.air.max(0.0);
                self.eau = self.eau.max(0.0);
                self.nourriture = self.nourriture.max(0.0);
                self.message = "⚠ Un colon a dû rentrer sur Terre faute de ressources".into();
            } else if self.colons < places && self.air > 30.0 && self.eau > 30.0 && self.nourriture > 30.0 && self.sol % 5 == 0 {
                let n = (places - self.colons).min(2);
                self.colons += n;
                self.message = format!("🚀 Une fusée amène {n} nouveaux colons !");
            }
            self.max_colons = self.max_colons.max(self.colons as i64);
        }
        for k in 0..6 {
            if appui(e, 440.0, 20.0 + k as f32 * 40.0, 190.0, 34.0) {
                let cout = MODULES[k].1 * (1.0 + self.modules[k] as f32 * 0.15);
                if self.metal >= cout {
                    self.metal -= cout;
                    self.modules[k] += 1;
                } else {
                    self.message = "Pas assez de métal".into();
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(if self.tempete > 0 { rgb(170, 110, 80) } else { rgb(230, 170, 130) });
        t.rect(0.0, 250.0, 430.0, 150.0, rgb(190, 90, 50));
        let mut x = 20.0;
        for (k, &n) in self.modules.iter().enumerate() {
            for _ in 0..n.min(6) {
                match k {
                    0 => {
                        t.rond(x + 15.0, 250.0, 16.0, Color32::from_rgba_unmultiplied(150, 230, 150, 180));
                    }
                    1 => {
                        t.poly(&[(x, 250.0), (x + 26.0, 250.0), (x + 30.0, 235.0), (x + 4.0, 235.0)], rgb(40, 60, 140));
                    }
                    2 => t.rect(x + 5.0, 225.0, 14.0, 25.0, rgb(120, 170, 220)),
                    3 => t.rect_rond(x + 2.0, 230.0, 22.0, 20.0, 6.0, rgb(220, 220, 230)),
                    4 => {
                        t.rond(x + 15.0, 250.0, 18.0, rgb(240, 240, 245));
                        t.rond(x + 15.0, 244.0, 4.0, rgb(255, 230, 120));
                    }
                    _ => {
                        t.poly(&[(x, 250.0), (x + 15.0, 220.0), (x + 30.0, 250.0)], gris(110));
                    }
                }
                x += 34.0;
                if x > 400.0 {
                    x = 20.0;
                }
            }
        }
        for k in 0..self.colons.min(30) {
            let cx = 30.0 + (k as f32 * 37.0 + self.sol as f32 * 3.0) % 380.0;
            t.rond(cx, 285.0, 5.0, Color32::WHITE);
            t.rond(cx, 285.0, 3.0, rgb(80, 140, 220));
        }
        let res = [("Air", self.air, rgb(200, 220, 255)), ("Eau", self.eau, rgb(80, 150, 240)), ("Nourriture", self.nourriture, rgb(110, 200, 90)), ("Énergie", self.energie, rgb(250, 210, 60))];
        for (k, (n, v, c)) in res.iter().enumerate() {
            let y = 20.0 + k as f32 * 26.0;
            t.texte_g(10.0, y, n, 12.0, gris(30));
            t.jauge(100.0, y - 6.0, 200.0, 12.0, v / 200.0, *c);
            t.texte_g(310.0, y, &format!("{v:.0}"), 12.0, gris(30));
        }
        t.texte_g(10.0, 130.0, &format!("Sol {} · {} colons · métal {:.0}", self.sol, self.colons, self.metal), 13.0, gris(30));
        t.texte_g(10.0, 380.0, &self.message, 12.0, Color32::WHITE);
        t.rect(430.0, 0.0, 210.0, H, rgb(50, 30, 30));
        for (k, &(n, prix)) in MODULES.iter().enumerate() {
            let cout = prix * (1.0 + self.modules[k] as f32 * 0.15);
            bouton(t, 440.0, 20.0 + k as f32 * 40.0, 190.0, 34.0, &format!("{n} ({}) {:.0}⛏", self.modules[k], cout), self.metal >= cout);
        }
    }
    fn score(&self) -> i64 {
        self.max_colons * 10 + self.sol as i64
    }
    fn fini(&self) -> bool {
        self.colons == 0
    }
}

// ---------------- Potager ----------------

const LEGUMES: [(&str, Color32, u32, [u32; 2]); 8] = [
    // nom, couleur, semaines pour pousser, semaines où on peut semer (de, à)
    ("Radis", Color32::from_rgb(230, 60, 90), 4, [10, 38]),
    ("Salade", Color32::from_rgb(120, 210, 80), 6, [10, 36]),
    ("Carotte", Color32::from_rgb(250, 140, 30), 10, [10, 28]),
    ("Tomate", Color32::from_rgb(230, 40, 30), 12, [16, 24]),
    ("Courgette", Color32::from_rgb(40, 130, 50), 9, [18, 26]),
    ("Haricot", Color32::from_rgb(90, 170, 60), 8, [18, 28]),
    ("Potiron", Color32::from_rgb(240, 120, 20), 16, [18, 24]),
    ("Fraise", Color32::from_rgb(220, 30, 60), 10, [12, 22]),
];

#[derive(Clone, Copy)]
struct Parcelle {
    legume: Option<usize>,
    age: u32,
    eau: f32,
    malade: bool,
}

pub struct Potager {
    parcelles: [Parcelle; 12],
    semaine: u32,
    graine: Option<usize>,
    arrosoir: bool,
    recoltes: i64,
    meteo: &'static str,
    minuterie: f32,
    message: String,
}

impl Potager {
    pub fn new() -> Self {
        Potager { parcelles: [Parcelle { legume: None, age: 0, eau: 0.5, malade: false }; 12], semaine: 10, graine: None, arrosoir: false, recoltes: 0, meteo: "☀", minuterie: 6.0, message: "Mi-mars : c'est le moment de semer des radis et des salades".into() }
    }
    fn mois(&self) -> &'static str {
        ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"][((self.semaine % 52) * 12 / 52) as usize]
    }
}

impl Jeu for Potager {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 6.0;
            self.semaine += 1;
            let s = self.semaine % 52;
            let r = rnd();
            self.meteo = if r < 0.35 { "🌧" } else if r < 0.5 { "⛅" } else if s > 22 && s < 34 && r > 0.85 { "🔥" } else { "☀" };
            for p in &mut self.parcelles {
                p.eau = (p.eau + match self.meteo {
                    "🌧" => 0.5,
                    "⛅" => -0.1,
                    "🔥" => -0.45,
                    _ => -0.25,
                })
                .clamp(0.0, 1.0);
                if let Some(l) = p.legume {
                    if p.eau > 0.15 && !p.malade {
                        p.age += 1;
                    }
                    if p.eau >= 0.95 && rnd() < 0.15 {
                        p.malade = true;
                    }
                    if p.eau == 0.0 || (s < 8 || s > 46) {
                        p.legume = None;
                        p.malade = false;
                        self.message = format!("Des {} sont morts ({})", LEGUMES[l].0.to_lowercase(), if p.eau == 0.0 { "trop sec" } else { "gel" });
                    }
                    if p.age > LEGUMES[l].2 + 4 {
                        p.legume = None;
                        self.message = format!("Des {} sont restés trop longtemps et ont pourri", LEGUMES[l].0.to_lowercase());
                    }
                }
            }
        }
        for k in 0..8 {
            if appui(e, 440.0, 20.0 + k as f32 * 36.0, 190.0, 30.0) {
                self.graine = Some(k);
                self.arrosoir = false;
            }
        }
        if appui(e, 440.0, 314.0, 92.0, 30.0) {
            self.arrosoir = true;
            self.graine = None;
        }
        if appui(e, 538.0, 314.0, 92.0, 30.0) {
            self.minuterie = 0.0;
        }
        for i in 0..12 {
            let (x, y) = (20.0 + (i % 4) as f32 * 100.0, 40.0 + (i / 4) as f32 * 110.0);
            if appui(e, x, y, 92.0, 100.0) {
                let s = self.semaine % 52;
                let p = &mut self.parcelles[i];
                if self.arrosoir {
                    p.eau = (p.eau + 0.4).min(1.0);
                } else if let Some(l) = p.legume {
                    if p.malade {
                        p.legume = None;
                        p.malade = false;
                        self.message = "Plants malades arrachés (trop d'eau)".into();
                    } else if p.age >= LEGUMES[l].2 {
                        p.legume = None;
                        self.recoltes += 1;
                        self.message = format!("Récolte de {} ! 🧺", LEGUMES[l].0.to_lowercase());
                    }
                } else if let Some(g) = self.graine {
                    let [a, b] = LEGUMES[g].3;
                    if s >= a && s <= b {
                        *p = Parcelle { legume: Some(g), age: 0, eau: p.eau, malade: false };
                    } else {
                        self.message = format!("Ce n'est pas la saison des {}", LEGUMES[g].0.to_lowercase());
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        let s = self.semaine % 52;
        let ciel = if s < 10 || s > 46 { rgb(200, 210, 225) } else if s < 36 { rgb(150, 210, 120) } else { rgb(190, 170, 110) };
        t.fond(ciel);
        for i in 0..12 {
            let (x, y) = (20.0 + (i % 4) as f32 * 100.0, 40.0 + (i / 4) as f32 * 110.0);
            let p = &self.parcelles[i];
            let terre = (90.0 + (1.0 - p.eau) * 60.0) as u8;
            t.rect_rond(x, y, 92.0, 100.0, 6.0, Color32::from_rgb(terre, (terre as f32 * 0.65) as u8, 40));
            if let Some(l) = p.legume {
                let (n, c, duree, _) = LEGUMES[l];
                let k = (p.age as f32 / duree as f32).min(1.0);
                for j in 0..4 {
                    let px = x + 16.0 + (j % 2) as f32 * 60.0;
                    let py = y + 30.0 + (j / 2) as f32 * 45.0;
                    t.rond(px, py, 4.0 + k * 10.0, if p.malade { rgb(130, 120, 60) } else { rgb(60, 160, 50) });
                    if k >= 1.0 {
                        t.rond(px + 4.0, py + 3.0, 6.0, c);
                    }
                }
                t.texte(x + 46.0, y + 92.0, &format!("{n} {}", if k >= 1.0 { "✓" } else { "" }), 10.0, Color32::WHITE);
            }
            t.jauge(x + 6.0, y + 4.0, 80.0, 5.0, p.eau, rgb(80, 150, 240));
        }
        t.texte_g(20.0, 18.0, &format!("{} · semaine {} ({}) · {} récoltes", self.meteo, self.semaine, self.mois(), self.recoltes), 14.0, gris(30));
        t.texte_g(20.0, 385.0, &self.message, 12.0, gris(30));
        t.rect(430.0, 0.0, 210.0, H, rgb(60, 50, 40));
        for (k, &(n, c, duree, [a, b])) in LEGUMES.iter().enumerate() {
            let ok = s >= a && s <= b;
            t.rect_rond(440.0, 20.0 + k as f32 * 36.0, 190.0, 30.0, 5.0, if self.graine == Some(k) { rgb(240, 170, 60) } else if ok { rgb(80, 110, 70) } else { rgb(80, 75, 70) });
            t.rond(455.0, 35.0 + k as f32 * 36.0, 7.0, c);
            t.texte_g(468.0, 35.0 + k as f32 * 36.0, &format!("{n} · {duree} sem.{}", if ok { "" } else { " (pas la saison)" }), 11.0, Color32::WHITE);
        }
        bouton(t, 440.0, 314.0, 92.0, 30.0, "🚿 Arroser", self.arrosoir);
        bouton(t, 538.0, 314.0, 92.0, 30.0, "⏭ Semaine", true);
    }
    fn score(&self) -> i64 {
        self.recoltes
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Ma ruche ----------------

pub struct Ruche {
    abeilles: f32,
    roles: [u32; 3],
    miel: f32,
    couvain: f32,
    jour: u32,
    minuterie: f32,
    recolte: f32,
    message: String,
    vol: Vec<(f32, f32, f32)>,
}

impl Ruche {
    pub fn new() -> Self {
        Ruche { abeilles: 10000.0, roles: [50, 30, 20], miel: 8.0, couvain: 2000.0, jour: 80, minuterie: 3.0, recolte: 0.0, message: "Printemps : les fleurs arrivent !".into(), vol: vec![] }
    }
    fn fleurs(&self) -> f32 {
        let j = self.jour % 365;
        if (90..270).contains(&j) {
            ((j as f32 - 90.0) / 180.0 * std::f32::consts::PI).sin()
        } else {
            0.0
        }
    }
    fn saison(&self) -> &'static str {
        match self.jour % 365 {
            80..=171 => "printemps",
            172..=263 => "été",
            264..=354 => "automne",
            _ => "hiver",
        }
    }
}

impl Jeu for Ruche {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        for b in &mut self.vol {
            b.0 += b.2.cos() * 60.0 * dt;
            b.1 += b.2.sin() * 60.0 * dt;
            b.2 += entre(-2.0, 2.0) * dt;
        }
        self.vol.retain(|b| b.0 > 0.0 && b.0 < 430.0 && b.1 > 0.0 && b.1 < 400.0);
        if rnd() < self.fleurs() * self.roles[0] as f32 * dt * 0.05 {
            self.vol.push((200.0, 200.0, rnd() * std::f32::consts::TAU));
        }
        if self.minuterie <= 0.0 {
            self.minuterie = 3.0;
            self.jour += 3;
            let total = self.roles.iter().sum::<u32>() as f32;
            let [b, n, g] = self.roles.map(|r| r as f32 / total * self.abeilles);
            self.miel += b * self.fleurs() * 0.00012 * 3.0;
            self.miel -= self.abeilles * 0.000015 * 3.0 * if self.saison() == "hiver" { 1.6 } else { 1.0 };
            let naissances = if self.saison() == "hiver" { 0.0 } else { (n * 0.08).min(self.miel.max(0.0) * 400.0) };
            self.couvain = naissances;
            self.abeilles += naissances - self.abeilles * 0.05;
            if rnd() < 0.15 && self.saison() != "hiver" {
                let attaque = 400.0 + rnd() * 800.0;
                let pertes = (attaque - g * 0.4).max(0.0);
                self.abeilles -= pertes;
                self.message = if pertes > 0.0 { format!("🐝 Des frelons ont attaqué : {:.0} abeilles perdues", pertes) } else { "🛡 Les gardiennes ont repoussé des frelons !".into() };
            }
            if self.miel < 0.0 {
                self.abeilles *= 0.7;
                self.miel = 0.0;
                self.message = "⚠ Plus de miel : la colonie a faim !".into();
            }
            if (self.jour % 365) / 3 == 355 / 3 {
                self.message = "❄ L'hiver arrive : il faut au moins 15 kg de miel".into();
            }
        }
        for k in 0..3 {
            if appui(e, 450.0, 60.0 + k as f32 * 60.0, 36.0, 30.0) && self.roles[k] > 5 {
                self.roles[k] -= 5;
            }
            if appui(e, 594.0, 60.0 + k as f32 * 60.0, 36.0, 30.0) {
                self.roles[k] += 5;
            }
        }
        if appui(e, 450.0, 260.0, 180.0, 36.0) && self.miel > 5.0 {
            let pris = self.miel - 5.0;
            self.recolte += pris;
            self.miel = 5.0;
            self.message = format!("Récolte : {:.1} kg de miel 🍯", pris);
        }
    }
    fn dessiner(&self, t: &Toile) {
        let f = self.fleurs();
        t.fond(if f > 0.0 { rgb(150, 210, 110) } else { rgb(190, 200, 210) });
        for k in 0..(f * 40.0) as usize {
            let x = (k as f32 * 97.3) % 420.0 + 5.0;
            let y = 280.0 + (k as f32 * 37.1) % 110.0;
            t.rond(x, y, 4.0, [rgb(250, 80, 120), rgb(250, 230, 60), rgb(180, 100, 240), Color32::WHITE][k % 4]);
        }
        t.rect(170.0, 220.0, 60.0, 60.0, rgb(110, 80, 50));
        for k in 0..4 {
            t.rect_rond(150.0, 120.0 + k as f32 * 26.0, 100.0, 24.0, 4.0, rgb(240, 200, 90));
        }
        t.poly(&[(140.0, 122.0), (260.0, 122.0), (200.0, 90.0)], rgb(170, 90, 50));
        t.rect(185.0, 210.0, 30.0, 6.0, gris(30));
        for &(x, y, _) in &self.vol {
            t.rond(x, y, 3.0, rgb(250, 200, 30));
            t.rond(x + 2.0, y, 2.0, gris(20));
        }
        t.texte_g(10.0, 16.0, &format!("Jour {} · {} · {:.0} abeilles", self.jour % 365, self.saison(), self.abeilles), 13.0, gris(30));
        t.texte_g(10.0, 36.0, &format!("Miel dans la ruche : {:.1} kg · récolté : {:.1} kg", self.miel, self.recolte), 13.0, gris(30));
        t.texte_g(10.0, 385.0, &self.message, 12.0, gris(30));
        t.rect(440.0, 0.0, 200.0, H, rgb(60, 50, 30));
        t.texte(540.0, 30.0, "Répartition", 15.0, Color32::WHITE);
        let total = self.roles.iter().sum::<u32>() as f32;
        for (k, n) in ["Butineuses (miel)", "Nourrices (bébés)", "Gardiennes (frelons)"].iter().enumerate() {
            let y = 60.0 + k as f32 * 60.0;
            bouton(t, 450.0, y, 36.0, 30.0, "−", true);
            t.texte(540.0, y + 15.0, &format!("{:.0} %", self.roles[k] as f32 / total * 100.0), 14.0, Color32::WHITE);
            bouton(t, 594.0, y, 36.0, 30.0, "+", true);
            t.texte(540.0, y + 42.0, n, 11.0, gris(210));
        }
        bouton(t, 450.0, 260.0, 180.0, 36.0, "🍯 Récolter le miel", self.miel > 5.0);
    }
    fn score(&self) -> i64 {
        self.recolte as i64
    }
    fn fini(&self) -> bool {
        self.abeilles < 500.0
    }
}
