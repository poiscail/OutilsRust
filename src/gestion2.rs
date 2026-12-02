//! Salle de gestion, jeux 2 : vétérinaire, hôtel, caserne de pompiers, cinéma, chauffeur de bus, magasin de jouets
//! à Noël, fabrique d'orages, ville médiévale, vie d'un chat, studio de jeux vidéo.
use crate::arcade::*;
use crate::casse1::bravo;
use crate::gestion1::{appui, bouton, euros, melanger};
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🐶 Vétérinaire", aide: "Examine l'animal avec les instruments (chaque examen prend du temps), puis choisis le bon soin.", creer: || Box::new(Veto::new()) },
        Def { nom: "🏨 Mon hôtel", aide: "Clique un client puis une chambre libre et propre du bon type. Clique une chambre sale pour la faire nettoyer. Améliore les chambres.", creer: || Box::new(Hotel::new()) },
        Def { nom: "🚒 Caserne de pompiers", aide: "Clique un feu ou un appel : le camion libre le plus proche y va. Achète des camions. Si 5 maisons brûlent, c'est perdu.", creer: || Box::new(Pompiers::new()) },
        Def { nom: "🎬 Mon cinéma", aide: "Clique un film puis une salle pour le programmer. Les films s'usent : loue-en de nouveaux. Pense au pop-corn !", creer: || Box::new(Cinema::new()) },
        Def { nom: "🚌 Chauffeur de bus", aide: "Z/▲ accélère, S/▼ freine, Espace ouvre les portes à l'arrêt. Respecte les feux rouges et ne rate aucun voyageur.", creer: || Box::new(Bus::new()) },
        Def { nom: "🎄 Magasin de jouets", aide: "Du 1er novembre à Noël : commande des jouets (livrés en 3 jours), suis les modes, ne tombe pas en rupture… ni avec trop de stock !", creer: || Box::new(Jouets::new()) },
        Def { nom: "⛈ Fabrique d'orages", aide: "Règle la chaleur, l'humidité et le vent. Clique le sol pour le chauffer. Fais grossir les nuages jusqu'à l'orage !", creer: || Box::new(Orage::new()) },
        Def { nom: "🏰 Ville médiévale", aide: "Choisis un bâtiment puis une case. Il faut des champs pour nourrir, du bois, de la pierre… et des remparts contre les pillards.", creer: || Box::new(Medieval::new()) },
        Def { nom: "🐱 Vie de chat", aide: "Flèches ou ZQSD pour bouger, Espace pour agir près d'un objet. Mange, dors, joue, réclame des câlins… et fais tomber des choses.", creer: || Box::new(Chat::new()) },
        Def { nom: "🎮 Studio de jeux vidéo", aide: "Choisis un genre, un thème et répartis le travail. Quand le jeu sort, les notes dépendent du bon dosage pour ce genre.", creer: || Box::new(Studio::new()) },
    ]
}

// ---------------- Vétérinaire ----------------

const ANIMAUX_VETO: [(&str, &str); 6] = [("Chien", "🐶"), ("Chat", "🐱"), ("Lapin", "🐰"), ("Hamster", "🐹"), ("Perroquet", "🦜"), ("Cheval", "🐴")];
const OUTILS_VETO: [&str; 4] = ["🩺 Stéthoscope", "🌡 Thermomètre", "☢ Radio", "💉 Prise de sang"];

// maladie, ce qu'on voit, résultat de chaque examen, soin
const MALADIES: [(&str, &str, [&str; 4], &str); 8] = [
    ("Rhume", "éternue beaucoup", ["respire un peu fort", "39,8 °C : fièvre", "rien de spécial", "normal"], "Sirop et repos"),
    ("Patte cassée", "boite", ["normal", "38,5 °C", "un os est cassé !", "normal"], "Plâtre"),
    ("Vers", "a maigri", ["normal", "38,6 °C", "rien de spécial", "des parasites !"], "Vermifuge"),
    ("Indigestion", "a vomi", ["le ventre gargouille", "38,7 °C", "l'estomac est gonflé", "normal"], "Diète légère"),
    ("Puces", "se gratte", ["normal", "38,5 °C", "rien de spécial", "normal"], "Anti-puces"),
    ("Allergie", "se gratte", ["normal", "38,6 °C", "rien de spécial", "allergie au pollen"], "Antihistaminique"),
    ("Otite", "secoue la tête", ["normal", "39,4 °C : un peu de fièvre", "rien de spécial", "infection légère"], "Gouttes pour l'oreille"),
    ("Dent cassée", "ne mange plus", ["normal", "38,5 °C", "une dent est cassée !", "normal"], "Soins dentaires"),
];

pub struct Veto {
    animal: usize,
    maladie: usize,
    examens: [bool; 4],
    choix: Vec<usize>,
    attente: Vec<(usize, usize)>,
    temps: f32,
    soignes: i64,
    erreurs: u32,
    retour: Option<(bool, f32)>,
}

impl Veto {
    pub fn new() -> Self {
        let mut v = Veto { animal: 0, maladie: 0, examens: [false; 4], choix: vec![], attente: vec![], temps: 0.0, soignes: 0, erreurs: 0, retour: None };
        for _ in 0..2 {
            v.attente.push((de(6), de(8)));
        }
        v.suivant();
        v
    }
    fn suivant(&mut self) {
        let (a, m) = if self.attente.is_empty() { (de(6), de(8)) } else { self.attente.remove(0) };
        self.animal = a;
        self.maladie = m;
        self.examens = [false; 4];
        let mut c: Vec<usize> = (0..8).filter(|&k| k != m).collect();
        melanger(&mut c);
        c.truncate(3);
        c.push(m);
        melanger(&mut c);
        self.choix = c;
    }
}

impl Jeu for Veto {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        if self.temps > 12.0 {
            self.temps = 0.0;
            if self.attente.len() < 6 {
                self.attente.push((de(6), de(8)));
            }
        }
        if let Some((_, ref mut t)) = self.retour {
            *t -= dt;
            if *t <= 0.0 {
                self.retour = None;
                self.suivant();
            }
            return;
        }
        for k in 0..4 {
            if appui(e, 260.0, 40.0 + k as f32 * 44.0, 170.0, 38.0) && !self.examens[k] {
                self.examens[k] = true;
                self.temps += 3.0;
            }
        }
        for (i, &m) in self.choix.clone().iter().enumerate() {
            if appui(e, 460.0, 40.0 + i as f32 * 50.0, 170.0, 42.0) {
                let ok = m == self.maladie;
                if ok {
                    self.soignes += 1;
                } else {
                    self.erreurs += 1;
                }
                self.retour = Some((ok, 2.0));
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(225, 240, 240));
        let (nom, dessin) = ANIMAUX_VETO[self.animal];
        let (mal, symptome, indices, _) = MALADIES[self.maladie];
        t.rect_rond(20.0, 30.0, 220.0, 220.0, 12.0, Color32::WHITE);
        t.texte(130.0, 120.0, dessin, 90.0, Color32::WHITE);
        t.texte(130.0, 210.0, &format!("{nom} : il {symptome}"), 13.0, gris(30));
        for (k, o) in OUTILS_VETO.iter().enumerate() {
            let y = 40.0 + k as f32 * 44.0;
            bouton(t, 260.0, y, 170.0, 38.0, o, !self.examens[k]);
        }
        let mut y = 230.0;
        t.texte_g(260.0, 220.0, "Résultats :", 13.0, gris(40));
        for k in 0..4 {
            if self.examens[k] {
                t.texte_g(265.0, y + 8.0, &format!("{} → {}", OUTILS_VETO[k].split(' ').nth(1).unwrap_or(""), indices[k]), 12.0, rgb(30, 70, 160));
                y += 20.0;
            }
        }
        t.texte(545.0, 22.0, "Quel soin ?", 14.0, gris(40));
        for (i, &m) in self.choix.iter().enumerate() {
            bouton(t, 460.0, 40.0 + i as f32 * 50.0, 170.0, 42.0, MALADIES[m].3, true);
        }
        t.texte_g(20.0, 270.0, &format!("Salle d'attente : {}", self.attente.iter().map(|a| ANIMAUX_VETO[a.0].1).collect::<Vec<_>>().join(" ")), 16.0, gris(40));
        t.texte_g(20.0, 300.0, &format!("{} soignés · {} erreurs", self.soignes, self.erreurs), 13.0, gris(40));
        if self.attente.len() >= 6 {
            t.texte_g(20.0, 320.0, "La salle d'attente est pleine, dépêche-toi !", 12.0, rgb(200, 60, 40));
        }
        if let Some((ok, _)) = self.retour {
            bravo(t, &if ok { format!("Bien vu, c'était : {mal}. Il va mieux !") } else { format!("Raté, c'était : {mal} ({})", MALADIES[self.maladie].3) });
        }
    }
    fn score(&self) -> i64 {
        self.soignes
    }
    fn fini(&self) -> bool {
        self.erreurs >= 5
    }
}

// ---------------- Mon hôtel ----------------

#[derive(Clone, Copy, PartialEq)]
enum Chambre {
    Libre,
    Occupee(u32),
    Sale,
    Menage(f32),
}

struct ClientHotel {
    sorte: usize,
    nuits: u32,
    patience: f32,
}

pub struct Hotel {
    chambres: Vec<(usize, Chambre)>,
    file: Vec<ClientHotel>,
    choisi: Option<usize>,
    argent: f32,
    note: f32,
    jour: u32,
    minuterie: f32,
    prochain: f32,
    message: String,
    nuitees: i64,
}

const SORTES_CHAMBRE: [(&str, f32); 3] = [("Simple", 60.0), ("Double", 90.0), ("Suite", 200.0)];

impl Hotel {
    pub fn new() -> Self {
        let chambres = (0..15).map(|i| (if i < 8 { 0 } else if i < 13 { 1 } else { 2 }, Chambre::Libre)).collect();
        Hotel { chambres, file: vec![], choisi: None, argent: 1000.0, note: 3.0, jour: 1, minuterie: 10.0, prochain: 1.0, message: "Des clients arrivent à la réception".into(), nuitees: 0 }
    }
    fn pos(i: usize) -> (f32, f32) {
        (150.0 + (i % 5) as f32 * 62.0, 40.0 + (2 - i / 5) as f32 * 100.0)
    }
}

impl Jeu for Hotel {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        self.prochain -= dt;
        if self.prochain <= 0.0 && self.file.len() < 5 {
            let s = if rnd() < 0.5 { 0 } else if rnd() < 0.75 { 1 } else { 2 };
            self.file.push(ClientHotel { sorte: s, nuits: 1 + de(4) as u32, patience: 1.0 });
            self.prochain = (8.0 - self.note).max(1.5) + entre(0.0, 2.0);
        }
        for c in &mut self.file {
            c.patience -= dt / 25.0;
        }
        let avant = self.file.len();
        self.file.retain(|c| c.patience > 0.0);
        if self.file.len() < avant {
            self.note = (self.note - 0.15).max(1.0);
            self.message = "Un client est reparti sans chambre".into();
        }
        for (_, c) in &mut self.chambres {
            if let Chambre::Menage(t) = c {
                *t -= dt;
                if *t <= 0.0 {
                    *c = Chambre::Libre;
                }
            }
        }
        if self.minuterie <= 0.0 {
            self.minuterie = 10.0;
            self.jour += 1;
            let mut recette = 0.0;
            for (s, c) in &mut self.chambres {
                if let Chambre::Occupee(n) = c {
                    recette += SORTES_CHAMBRE[*s].1;
                    self.nuitees += 1;
                    *c = if *n <= 1 { Chambre::Sale } else { Chambre::Occupee(*n - 1) };
                }
            }
            self.argent += recette - 150.0;
            self.message = format!("Jour {} : +{} de nuitées, -150 € de frais", self.jour, euros(recette));
        }
        for i in 0..self.file.len() {
            if appui(e, 10.0, 40.0 + i as f32 * 60.0, 120.0, 54.0) {
                self.choisi = Some(i);
            }
        }
        for i in 0..self.chambres.len() {
            let (x, y) = Self::pos(i);
            if appui(e, x, y, 56.0, 80.0) {
                let (s, etat) = self.chambres[i];
                match (etat, self.choisi) {
                    (Chambre::Sale, _) => {
                        if self.argent >= 15.0 {
                            self.argent -= 15.0;
                            self.chambres[i].1 = Chambre::Menage(4.0);
                        }
                    }
                    (Chambre::Libre, Some(c)) if c < self.file.len() => {
                        let client = self.file.remove(c);
                        if client.sorte == s {
                            self.note = (self.note + 0.08).min(5.0);
                            self.message = "Client ravi de sa chambre !".into();
                        } else if s > client.sorte {
                            self.note = (self.note + 0.12).min(5.0);
                            self.message = "Surclassement offert : client enchanté (mais payé au prix bas)".into();
                        } else {
                            self.note = (self.note - 0.2).max(1.0);
                            self.message = "Chambre trop petite : client mécontent".into();
                        }
                        self.chambres[i].1 = Chambre::Occupee(client.nuits);
                        self.choisi = None;
                    }
                    _ => {}
                }
            }
        }
        if appui(e, 470.0, 350.0, 160.0, 36.0) && self.argent >= 3000.0 {
            if let Some(c) = self.chambres.iter_mut().find(|c| c.0 < 2 && c.1 == Chambre::Libre) {
                c.0 += 1;
                self.argent -= 3000.0;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 190, 230));
        t.rect(140.0, 30.0, 320.0, 320.0, rgb(230, 210, 180));
        t.rect(130.0, 20.0, 340.0, 14.0, rgb(150, 60, 50));
        for (i, &(s, c)) in self.chambres.iter().enumerate() {
            let (x, y) = Self::pos(i);
            let fond = match c {
                Chambre::Libre => rgb(180, 230, 180),
                Chambre::Occupee(_) => rgb(250, 220, 140),
                Chambre::Sale => rgb(190, 160, 120),
                Chambre::Menage(_) => rgb(170, 200, 240),
            };
            t.rect_rond(x, y, 56.0, 80.0, 4.0, fond);
            t.texte(x + 28.0, y + 14.0, SORTES_CHAMBRE[s].0, 10.0, gris(30));
            let etat = match c {
                Chambre::Libre => "libre".to_string(),
                Chambre::Occupee(n) => format!("{n} nuit(s)"),
                Chambre::Sale => "sale 🧹".into(),
                Chambre::Menage(_) => "ménage…".into(),
            };
            t.texte(x + 28.0, y + 50.0, &etat, 10.0, gris(40));
        }
        t.texte(70.0, 20.0, "Réception", 13.0, gris(30));
        for (i, c) in self.file.iter().enumerate() {
            let y = 40.0 + i as f32 * 60.0;
            t.rect_rond(10.0, y, 120.0, 54.0, 6.0, if self.choisi == Some(i) { rgb(250, 190, 70) } else { Color32::WHITE });
            t.texte_g(16.0, y + 14.0, &format!("Veut : {}", SORTES_CHAMBRE[c.sorte].0), 11.0, gris(30));
            t.texte_g(16.0, y + 30.0, &format!("{} nuit(s)", c.nuits), 11.0, gris(60));
            t.jauge(16.0, y + 42.0, 108.0, 5.0, c.patience, rgb(90, 190, 90));
        }
        t.rect(460.0, 0.0, 180.0, H, rgb(50, 60, 80));
        t.texte(550.0, 40.0, &euros(self.argent), 18.0, rgb(255, 230, 150));
        t.texte(550.0, 70.0, &format!("{} {:.1}", "★".repeat(self.note.round() as usize), self.note), 16.0, rgb(255, 210, 60));
        t.texte(550.0, 100.0, &format!("Jour {}", self.jour), 14.0, Color32::WHITE);
        t.texte_g(470.0, 140.0, "Vert : libre", 11.0, gris(220));
        t.texte_g(470.0, 156.0, "Jaune : occupée", 11.0, gris(220));
        t.texte_g(470.0, 172.0, "Marron : sale (15 €)", 11.0, gris(220));
        bouton(t, 470.0, 350.0, 160.0, 36.0, "Agrandir une chambre 3000 €", self.argent >= 3000.0);
        t.texte_g(10.0, 386.0, &self.message, 12.0, gris(20));
    }
    fn score(&self) -> i64 {
        self.nuitees
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Caserne de pompiers ----------------

const PW: usize = 10;
const PH: usize = 7;

struct Camion {
    x: f32,
    y: f32,
    cible: Option<(usize, usize)>,
}

pub struct Pompiers {
    feux: [[f32; PW]; PH],
    brules: [[bool; PW]; PH],
    camions: Vec<Camion>,
    caserne: (usize, usize),
    points: i64,
    perdues: u32,
    minuterie: f32,
    sauvetages: Vec<((usize, usize), f32)>,
}

impl Pompiers {
    pub fn new() -> Self {
        let caserne = (4, 3);
        let (cx, cy) = Self::centre(caserne);
        Pompiers { feux: [[0.0; PW]; PH], brules: [[false; PW]; PH], camions: vec![Camion { x: cx, y: cy, cible: None }, Camion { x: cx + 8.0, y: cy, cible: None }], caserne, points: 0, perdues: 0, minuterie: 3.0, sauvetages: vec![] }
    }
    fn centre(c: (usize, usize)) -> (f32, f32) {
        (40.0 + c.0 as f32 * 58.0, 40.0 + c.1 as f32 * 52.0)
    }
}

impl Jeu for Pompiers {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.perdues >= 5 {
            return;
        }
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = (5.0 - self.points as f32 * 0.02).max(1.8);
            let (x, y) = (de(PW), de(PH));
            if (x, y) != self.caserne && !self.brules[y][x] {
                if rnd() < 0.25 {
                    self.sauvetages.push(((x, y), 18.0));
                } else if self.feux[y][x] == 0.0 {
                    self.feux[y][x] = 0.1;
                }
            }
        }
        for s in &mut self.sauvetages {
            s.1 -= dt;
        }
        let avant = self.sauvetages.len();
        self.sauvetages.retain(|s| s.1 > 0.0);
        self.points -= (avant - self.sauvetages.len()) as i64 * 5;
        // le feu grandit et se propage
        let mut nouveaux = vec![];
        for y in 0..PH {
            for x in 0..PW {
                let f = &mut self.feux[y][x];
                if *f > 0.0 {
                    *f += dt * 0.05;
                    if *f >= 1.0 {
                        *f = 0.0;
                        self.brules[y][x] = true;
                        self.perdues += 1;
                    } else if *f > 0.5 && rnd() < dt * 0.08 {
                        let (dx, dy) = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)][de(4)];
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx >= 0 && ny >= 0 && (nx as usize) < PW && (ny as usize) < PH {
                            nouveaux.push((nx as usize, ny as usize));
                        }
                    }
                }
            }
        }
        for (x, y) in nouveaux {
            if self.feux[y][x] == 0.0 && !self.brules[y][x] && (x, y) != self.caserne {
                self.feux[y][x] = 0.1;
            }
        }
        // camions
        let caserne = Self::centre(self.caserne);
        for c in &mut self.camions {
            let but = c.cible.map(Self::centre).unwrap_or(caserne);
            let (dx, dy) = (but.0 - c.x, but.1 - c.y);
            // on roule d'abord en x, puis en y (les rues)
            let v = 90.0 * dt;
            if dx.abs() > 2.0 {
                c.x += dx.signum() * v.min(dx.abs());
            } else if dy.abs() > 2.0 {
                c.y += dy.signum() * v.min(dy.abs());
            } else if let Some((x, y)) = c.cible {
                if self.feux[y][x] > 0.0 {
                    self.feux[y][x] -= dt * 0.25;
                    if self.feux[y][x] <= 0.0 {
                        self.feux[y][x] = 0.0;
                        self.points += 10;
                        c.cible = None;
                    }
                } else if let Some(i) = self.sauvetages.iter().position(|s| s.0 == (x, y)) {
                    self.sauvetages.remove(i);
                    self.points += 15;
                    c.cible = None;
                } else {
                    c.cible = None;
                }
            }
        }
        if appui(e, 450.0, 370.0, 180.0, 26.0) && self.points >= 60 {
            self.points -= 60;
            self.camions.push(Camion { x: caserne.0, y: caserne.1, cible: None });
        }
        if e.clic {
            if let Some(s) = e.souris {
                let (x, y) = (((s.x - 11.0) / 58.0) as i32, ((s.y - 14.0) / 52.0) as i32);
                if x >= 0 && y >= 0 && (x as usize) < PW && (y as usize) < PH {
                    let c = (x as usize, y as usize);
                    let urgent = self.feux[c.1][c.0] > 0.0 || self.sauvetages.iter().any(|s| s.0 == c);
                    if urgent && !self.camions.iter().any(|k| k.cible == Some(c)) {
                        let p = Self::centre(c);
                        if let Some(k) = self.camions.iter_mut().filter(|k| k.cible.is_none()).min_by(|a, b| dist((a.x, a.y), p).total_cmp(&dist((b.x, b.y), p))) {
                            k.cible = Some(c);
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(gris(110));
        for y in 0..PH {
            for x in 0..PW {
                let (cx, cy) = Self::centre((x, y));
                let c = if (x, y) == self.caserne { rgb(200, 50, 40) } else if self.brules[y][x] { gris(40) } else { [rgb(230, 200, 160), rgb(200, 220, 230), rgb(240, 230, 200)][(x * 7 + y * 3) % 3] };
                t.rect(cx - 22.0, cy - 18.0, 44.0, 36.0, c);
                if (x, y) == self.caserne {
                    t.texte(cx, cy, "🚒", 18.0, Color32::WHITE);
                }
                let f = self.feux[y][x];
                if f > 0.0 {
                    let r = 8.0 + f * 14.0;
                    t.poly(&[(cx - r, cy + 12.0), (cx, cy + 12.0 - r * 2.0), (cx + r, cy + 12.0)], rgb(250, 120, 20));
                    t.poly(&[(cx - r * 0.5, cy + 12.0), (cx, cy + 12.0 - r), (cx + r * 0.5, cy + 12.0)], rgb(255, 230, 60));
                }
            }
        }
        for &((x, y), t_) in &self.sauvetages {
            let (cx, cy) = Self::centre((x, y));
            t.rond(cx, cy - 22.0, 9.0, if (t_ * 4.0) as i32 % 2 == 0 { rgb(60, 120, 250) } else { Color32::WHITE });
            t.texte(cx, cy - 22.0, "!", 12.0, rgb(200, 30, 30));
        }
        for c in &self.camions {
            t.rect_rond(c.x - 8.0, c.y - 5.0, 16.0, 10.0, 2.0, rgb(230, 30, 30));
            t.rect(c.x - 2.0, c.y - 8.0, 4.0, 3.0, rgb(60, 120, 250));
        }
        t.rect(0.0, 366.0, L, 34.0, Color32::from_black_alpha(150));
        t.texte_g(10.0, 383.0, &format!("{} points · {} camions · maisons perdues {}/5", self.points, self.camions.len(), self.perdues), 13.0, Color32::WHITE);
        bouton(t, 450.0, 370.0, 180.0, 26.0, "Acheter un camion (60 pts)", self.points >= 60);
        if self.perdues >= 5 {
            bravo(t, "5 maisons ont brûlé… (R pour rejouer)");
        }
    }
    fn score(&self) -> i64 {
        self.points
    }
    fn fini(&self) -> bool {
        self.perdues >= 5
    }
}

// ---------------- Mon cinéma ----------------

const FILMS: [(&str, &str); 16] = [
    ("Les Robots de Mars", "SF"), ("Le Dragon timide", "Animation"), ("Course à Paris", "Action"), ("Le Mystère du phare", "Policier"),
    ("Amour à Venise", "Romance"), ("La Maison qui craque", "Horreur"), ("Mon voisin le yéti", "Comédie"), ("Pirates des glaces", "Aventure"),
    ("Le Dernier Pingouin", "Animation"), ("Opération Fromage", "Comédie"), ("Galaxie perdue", "SF"), ("Le Train de minuit", "Policier"),
    ("Super Mamie", "Action"), ("La Forêt chante", "Animation"), ("Le Chevalier sans cheval", "Aventure"), ("Panique au zoo", "Comédie"),
];

struct Film {
    id: usize,
    succes: f32,
}

pub struct Cinema {
    films: Vec<Film>,
    salles: [Option<usize>; 3],
    choisi: Option<usize>,
    offres: Vec<(usize, f32, f32)>,
    argent: f32,
    popcorn: u32,
    prix_popcorn: f32,
    jour: u32,
    minuterie: f32,
    spectateurs: i64,
    message: String,
}

impl Cinema {
    pub fn new() -> Self {
        let mut c = Cinema { films: vec![Film { id: 0, succes: 0.8 }, Film { id: 1, succes: 0.7 }], salles: [Some(0), Some(1), None], choisi: None, offres: vec![], argent: 3000.0, popcorn: 200, prix_popcorn: 4.0, jour: 1, minuterie: 8.0, spectateurs: 0, message: "Programme tes salles".into() };
        c.nouvelles_offres();
        c
    }
    fn nouvelles_offres(&mut self) {
        self.offres.clear();
        while self.offres.len() < 3 {
            let id = de(FILMS.len());
            if !self.films.iter().any(|f| f.id == id) && !self.offres.iter().any(|o| o.0 == id) {
                let s = entre(0.4, 1.0);
                self.offres.push((id, s, (s * 4000.0).round()));
            }
        }
    }
}

impl Jeu for Cinema {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 8.0;
            self.jour += 1;
            let capacites = [120.0, 80.0, 50.0];
            let mut billets = 0.0;
            let mut vus = 0;
            for (k, s) in self.salles.iter().enumerate() {
                if let Some(f) = s {
                    let film = &self.films[*f];
                    let n = (capacites[k] * 3.0 * film.succes * entre(0.6, 1.1)).min(capacites[k] * 3.0) as u32;
                    vus += n;
                    billets += n as f32 * 9.0;
                }
            }
            let envie = (8.0 / self.prix_popcorn).clamp(0.1, 1.0) * 0.5;
            let vendus = ((vus as f32 * envie) as u32).min(self.popcorn);
            self.popcorn -= vendus;
            let recette = billets + vendus as f32 * self.prix_popcorn;
            self.argent += recette - 400.0;
            self.spectateurs += vus as i64;
            for f in &mut self.films {
                f.succes *= 0.88;
            }
            self.message = format!("Jour {} : {} spectateurs, {} pop-corn, +{}", self.jour, vus, vendus, euros(recette));
            if self.jour % 3 == 0 {
                self.nouvelles_offres();
            }
        }
        for i in 0..self.films.len().min(6) {
            if appui(e, 10.0, 40.0 + i as f32 * 44.0, 200.0, 40.0) {
                self.choisi = Some(i);
            }
        }
        for k in 0..3 {
            if appui(e, 230.0, 40.0 + k as f32 * 90.0, 200.0, 80.0) {
                if let Some(f) = self.choisi {
                    self.salles[k] = Some(f);
                    self.choisi = None;
                }
            }
        }
        for (i, &(id, s, prix)) in self.offres.clone().iter().enumerate() {
            if appui(e, 450.0, 40.0 + i as f32 * 60.0, 180.0, 54.0) && self.argent >= prix {
                self.argent -= prix;
                if self.films.len() >= 6 {
                    // on retire le film le moins vu, pas à l'affiche
                    if let Some(j) = (0..self.films.len()).filter(|j| !self.salles.contains(&Some(*j))).min_by(|a, b| self.films[*a].succes.total_cmp(&self.films[*b].succes)) {
                        self.films.remove(j);
                        for s in self.salles.iter_mut().flatten() {
                            if *s > j {
                                *s -= 1;
                            }
                        }
                    }
                }
                self.films.push(Film { id, succes: s });
                self.offres.remove(i);
                return;
            }
        }
        if appui(e, 450.0, 240.0, 180.0, 30.0) && self.argent >= 100.0 {
            self.argent -= 100.0;
            self.popcorn += 200;
        }
        if appui(e, 450.0, 280.0, 40.0, 28.0) {
            self.prix_popcorn = (self.prix_popcorn - 0.5).max(1.0);
        }
        if appui(e, 590.0, 280.0, 40.0, 28.0) {
            self.prix_popcorn += 0.5;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 20, 30));
        t.texte(110.0, 20.0, "Mes films", 14.0, Color32::WHITE);
        for (i, f) in self.films.iter().enumerate().take(6) {
            let y = 40.0 + i as f32 * 44.0;
            t.rect_rond(10.0, y, 200.0, 40.0, 5.0, if self.choisi == Some(i) { rgb(240, 170, 60) } else { rgb(90, 50, 70) });
            t.texte_g(16.0, y + 12.0, FILMS[f.id].0, 12.0, Color32::WHITE);
            t.texte_g(16.0, y + 28.0, FILMS[f.id].1, 10.0, gris(200));
            t.jauge(120.0, y + 24.0, 80.0, 6.0, f.succes, rgb(250, 200, 60));
        }
        t.texte(330.0, 20.0, "Salles", 14.0, Color32::WHITE);
        for k in 0..3 {
            let y = 40.0 + k as f32 * 90.0;
            t.rect_rond(230.0, y, 200.0, 80.0, 8.0, rgb(120, 30, 40));
            t.rect(240.0, y + 8.0, 180.0, 40.0, gris(230));
            let titre = self.salles[k].and_then(|f| self.films.get(f)).map(|f| FILMS[f.id].0).unwrap_or("(vide)");
            t.texte(330.0, y + 28.0, titre, 12.0, gris(30));
            t.texte(330.0, y + 64.0, &format!("Salle {} · {} places", k + 1, [120, 80, 50][k]), 11.0, Color32::WHITE);
        }
        t.texte(540.0, 20.0, "À louer", 14.0, Color32::WHITE);
        for (i, &(id, s, prix)) in self.offres.iter().enumerate() {
            let y = 40.0 + i as f32 * 60.0;
            t.rect_rond(450.0, y, 180.0, 54.0, 6.0, if self.argent >= prix { rgb(60, 80, 120) } else { rgb(70, 70, 70) });
            t.texte_g(456.0, y + 12.0, FILMS[id].0, 11.0, Color32::WHITE);
            t.texte_g(456.0, y + 28.0, &format!("{} · {}", FILMS[id].1, euros(prix)), 10.0, rgb(255, 230, 150));
            t.jauge(456.0, y + 40.0, 160.0, 5.0, s, rgb(250, 200, 60));
        }
        bouton(t, 450.0, 240.0, 180.0, 30.0, &format!("🍿 +200 pop-corn ({} en stock)", self.popcorn), self.argent >= 100.0);
        bouton(t, 450.0, 280.0, 40.0, 28.0, "−", true);
        t.texte(540.0, 294.0, &format!("pop-corn {}", euros(self.prix_popcorn)), 11.0, Color32::WHITE);
        bouton(t, 590.0, 280.0, 40.0, 28.0, "+", true);
        t.texte(540.0, 340.0, &euros(self.argent), 18.0, rgb(255, 230, 150));
        t.texte_g(10.0, 385.0, &self.message, 12.0, gris(220));
    }
    fn score(&self) -> i64 {
        self.spectateurs
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Chauffeur de bus ----------------

struct Arret {
    x: f32,
    attente: u32,
    descendent: u32,
    servi: bool,
}

pub struct Bus {
    x: f32,
    v: f32,
    arrets: Vec<Arret>,
    feux: Vec<(f32, f32)>,
    passagers: u32,
    portes: f32,
    points: i64,
    message: String,
    temps: f32,
    fin: bool,
}

impl Bus {
    pub fn new() -> Self {
        let mut arrets = vec![];
        let mut feux = vec![];
        let mut x = 400.0;
        for k in 0..8 {
            arrets.push(Arret { x, attente: 1 + de(6) as u32, descendent: if k == 0 { 0 } else { de(4) as u32 }, servi: false });
            feux.push((x + entre(200.0, 400.0), rnd() * 10.0));
            x += entre(700.0, 1100.0);
        }
        Bus { x: 0.0, v: 0.0, arrets, feux, passagers: 3, portes: 0.0, points: 0, message: "Direction le premier arrêt !".into(), temps: 0.0, fin: false }
    }
    fn feu_rouge(&self, k: usize) -> bool {
        (self.temps + self.feux[k].1) % 10.0 < 4.0
    }
}

impl Jeu for Bus {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin {
            return;
        }
        self.temps += dt;
        if self.portes > 0.0 {
            self.portes -= dt;
            return;
        }
        let m = e.solo;
        let acc = if m.h { 60.0 } else if m.b { -160.0 } else { -10.0 };
        self.v = (self.v + acc * dt).clamp(0.0, 180.0);
        let avant = self.x;
        self.x += self.v * dt;
        for k in 0..self.feux.len() {
            let fx = self.feux[k].0;
            if avant < fx && self.x >= fx && self.feu_rouge(k) {
                self.points -= 30;
                self.message = "Feu rouge grillé ! -30".into();
            }
        }
        for a in &mut self.arrets {
            if !a.servi && self.x > a.x + 40.0 {
                a.servi = true;
                self.points -= 20;
                self.message = "Arrêt raté ! Les voyageurs sont fâchés".into();
            }
        }
        if m.appui[4] && self.v < 5.0 {
            if let Some(a) = self.arrets.iter_mut().find(|a| !a.servi && (self.x - a.x).abs() < 40.0) {
                let precision = (40.0 - (self.x - a.x).abs()) as i64 / 4;
                let desc = a.descendent.min(self.passagers);
                self.passagers = self.passagers - desc + a.attente;
                self.points += (a.attente + desc) as i64 * 5 + precision;
                self.message = format!("{} montent, {} descendent", a.attente, desc);
                a.servi = true;
                self.portes = 1.5;
                self.v = 0.0;
            }
        }
        if self.arrets.iter().all(|a| a.servi) && self.x > self.arrets.last().unwrap().x + 300.0 {
            self.fin = true;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 200, 240));
        let cam = self.x - 150.0;
        for k in 0..20 {
            let x = (k as f32 * 120.0 - cam * 0.5).rem_euclid(1200.0) - 100.0;
            t.rect(x, 120.0 + (k % 3) as f32 * 30.0, 90.0, 200.0, [rgb(220, 190, 160), rgb(200, 200, 215), rgb(230, 210, 190)][k % 3]);
            for w in 0..3 {
                t.rect(x + 12.0 + w as f32 * 26.0, 150.0 + (k % 3) as f32 * 30.0, 14.0, 18.0, rgb(120, 160, 200));
            }
        }
        t.rect(0.0, 300.0, L, 100.0, gris(70));
        t.rect(0.0, 290.0, L, 12.0, gris(170));
        for k in 0..12 {
            let x = (k as f32 * 80.0 - cam).rem_euclid(960.0) - 80.0;
            t.rect(x, 345.0, 40.0, 4.0, Color32::WHITE);
        }
        for a in &self.arrets {
            let x = a.x - cam;
            if x > -60.0 && x < L + 60.0 {
                t.rect(x - 2.0, 230.0, 4.0, 62.0, gris(60));
                t.rect_rond(x - 14.0, 222.0, 28.0, 18.0, 3.0, rgb(40, 120, 220));
                t.texte(x, 231.0, "BUS", 9.0, Color32::WHITE);
                if !a.servi {
                    for p in 0..a.attente {
                        t.rond(x + 18.0 + p as f32 * 9.0, 276.0, 4.0, rgb(250, 210, 170));
                        t.rect(x + 15.0 + p as f32 * 9.0, 280.0, 6.0, 10.0, rgb(200, 80, 120));
                    }
                }
            }
        }
        for (k, &(fx, _)) in self.feux.iter().enumerate() {
            let x = fx - cam;
            if x > -30.0 && x < L + 30.0 {
                t.rect(x - 2.0, 230.0, 4.0, 60.0, gris(30));
                t.rect_rond(x - 8.0, 210.0, 16.0, 30.0, 3.0, gris(20));
                let rouge = self.feu_rouge(k);
                t.rond(x, 218.0, 5.0, if rouge { rgb(240, 40, 40) } else { gris(60) });
                t.rond(x, 232.0, 5.0, if rouge { gris(60) } else { rgb(40, 220, 60) });
                t.rect(x - 2.0, 300.0, 4.0, 60.0, Color32::WHITE);
            }
        }
        // le bus
        let bx = 150.0;
        t.rect_rond(bx - 90.0, 250.0, 120.0, 56.0, 8.0, rgb(40, 140, 80));
        for w in 0..4 {
            t.rect(bx - 82.0 + w as f32 * 26.0, 258.0, 20.0, 18.0, rgb(190, 225, 250));
        }
        t.rect(bx + 10.0, 258.0, 14.0, 40.0, if self.portes > 0.0 { gris(30) } else { rgb(190, 225, 250) });
        t.rond(bx - 60.0, 308.0, 10.0, gris(20));
        t.rond(bx + 5.0, 308.0, 10.0, gris(20));
        t.rect(0.0, 0.0, L, 30.0, Color32::from_black_alpha(140));
        t.texte_g(10.0, 15.0, &format!("{:.0} km/h · {} passagers · {} points · {}", self.v * 0.25, self.passagers, self.points, self.message), 13.0, Color32::WHITE);
        if self.fin {
            bravo(t, &format!("Terminus ! {} points (R pour rejouer)", self.points));
        }
    }
    fn score(&self) -> i64 {
        self.points
    }
    fn fini(&self) -> bool {
        self.fin
    }
}

// ---------------- Magasin de jouets ----------------

const JOUETS: [(&str, &str, f32, f32); 8] = [
    ("Peluche", "🧸", 8.0, 20.0), ("Petite voiture", "🚗", 3.0, 9.0), ("Poupée", "🪆", 10.0, 25.0), ("Ballon", "⚽", 5.0, 15.0),
    ("Jeu de société", "🎲", 12.0, 30.0), ("Robot", "🤖", 25.0, 60.0), ("Puzzle", "🧩", 6.0, 16.0), ("Console", "🎮", 120.0, 250.0),
];

pub struct Jouets {
    jour: u32,
    stock: [u32; 8],
    livraisons: Vec<(u32, usize, u32)>,
    mode: [f32; 8],
    argent: f32,
    vendus: [u32; 8],
    manques: u32,
    minuterie: f32,
    message: String,
    fin: bool,
    profit: f32,
}

impl Jouets {
    pub fn new() -> Self {
        Jouets { jour: 1, stock: [10; 8], livraisons: vec![], mode: [1.0; 8], argent: 2000.0, vendus: [0; 8], manques: 0, minuterie: 4.0, message: "1er novembre : le magasin ouvre !".into(), fin: false, profit: 0.0 }
    }
}

impl Jeu for Jouets {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin {
            return;
        }
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 4.0;
            self.jour += 1;
            let jour = self.jour;
            for &(_, k, n) in self.livraisons.iter().filter(|l| l.0 <= jour) {
                self.stock[k] += n;
            }
            self.livraisons.retain(|l| l.0 > jour);
            if rnd() < 0.15 {
                let k = de(8);
                self.mode[k] = entre(2.0, 3.5);
                self.message = format!("📺 À la télé : tout le monde veut un(e) {} !", JOUETS[k].0.to_lowercase());
            }
            let affluence = 1.0 + (self.jour as f32 / 54.0).powi(3) * 6.0;
            let mut recette = 0.0;
            for k in 0..8 {
                self.mode[k] = 1.0 + (self.mode[k] - 1.0) * 0.93;
                let prix_rel = 30.0 / JOUETS[k].3.max(8.0);
                let demande = (affluence * self.mode[k] * prix_rel * entre(0.5, 1.5) * 2.0) as u32;
                let v = demande.min(self.stock[k]);
                self.manques += demande - v;
                self.stock[k] -= v;
                self.vendus[k] += v;
                recette += v as f32 * JOUETS[k].3;
            }
            self.argent += recette - 60.0;
            if self.jour >= 54 {
                // le lendemain de Noël : les restes sont bradés
                let reste: f32 = (0..8).map(|k| self.stock[k] as f32 * JOUETS[k].2 * 0.4).sum();
                self.argent += reste;
                self.profit = self.argent - 2000.0;
                self.fin = true;
            }
        }
        for k in 0..8 {
            for (j, q) in [10u32, 50].iter().enumerate() {
                let cout = JOUETS[k].2 * *q as f32;
                if appui(e, 470.0 + j as f32 * 82.0, 30.0 + k as f32 * 40.0, 78.0, 32.0) && self.argent >= cout {
                    self.argent -= cout;
                    self.livraisons.push((self.jour + 3, k, *q));
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 30, 40));
        for k in 0..30 {
            let x = (k as f32 * 73.0 + self.jour as f32 * 5.0) % 460.0;
            let y = (k as f32 * 53.0 + self.minuterie * 20.0) % 400.0;
            t.rond(x, y, 2.0, Color32::from_white_alpha(150));
        }
        let date = if self.jour <= 30 { format!("{} novembre", self.jour) } else { format!("{} décembre", self.jour - 30) };
        t.texte_g(10.0, 16.0, &format!("🎄 {date} · {} · {} clients repartis les mains vides", euros(self.argent), self.manques), 14.0, Color32::WHITE);
        for (k, &(n, d, _, prix)) in JOUETS.iter().enumerate() {
            let y = 30.0 + k as f32 * 40.0;
            t.rect_rond(10.0, y, 450.0, 36.0, 6.0, Color32::from_white_alpha(30));
            t.texte_g(16.0, y + 18.0, &format!("{d} {n} ({})", euros(prix)), 13.0, Color32::WHITE);
            t.texte_g(210.0, y + 18.0, &format!("stock {}", self.stock[k]), 13.0, if self.stock[k] == 0 { rgb(255, 150, 140) } else { Color32::WHITE });
            let arrive: u32 = self.livraisons.iter().filter(|l| l.1 == k).map(|l| l.2).sum();
            if arrive > 0 {
                t.texte_g(290.0, y + 18.0, &format!("+{arrive} en route"), 11.0, rgb(180, 230, 180));
            }
            if self.mode[k] > 1.5 {
                t.texte_g(390.0, y + 18.0, "🔥 à la mode", 11.0, rgb(255, 220, 120));
            }
            bouton(t, 470.0, y, 78.0, 32.0, &format!("+10 ({:.0}€)", JOUETS[k].2 * 10.0), self.argent >= JOUETS[k].2 * 10.0);
            bouton(t, 552.0, y, 78.0, 32.0, &format!("+50 ({:.0}€)", JOUETS[k].2 * 50.0), self.argent >= JOUETS[k].2 * 50.0);
        }
        t.texte_g(10.0, 380.0, &self.message, 13.0, rgb(255, 230, 150));
        if self.fin {
            bravo(t, &format!("Joyeux Noël ! Bénéfice : {} (R pour rejouer)", euros(self.profit)));
        }
    }
    fn score(&self) -> i64 {
        if self.fin { self.profit as i64 } else { (self.argent - 2000.0) as i64 }
    }
    fn fini(&self) -> bool {
        self.fin
    }
}

// ---------------- Fabrique d'orages ----------------

struct Nuage {
    x: f32,
    taille: f32,
    charge: f32,
}

pub struct Orage {
    chaleur: f32,
    humidite: f32,
    vent: f32,
    nuages: Vec<Nuage>,
    gouttes: Vec<(f32, f32, bool)>,
    eclairs: Vec<(Vec<(f32, f32)>, f32)>,
    sol: [f32; 16],
    total: i64,
}

impl Orage {
    pub fn new() -> Self {
        Orage { chaleur: 0.5, humidite: 0.5, vent: 0.3, nuages: vec![], gouttes: vec![], eclairs: vec![], sol: [0.0; 16], total: 0 }
    }
}

impl Jeu for Orage {
    fn maj(&mut self, dt: f32, e: &Entree) {
        for (k, v) in [&mut self.chaleur, &mut self.humidite, &mut self.vent].into_iter().enumerate() {
            if appui(e, 470.0, 40.0 + k as f32 * 60.0, 36.0, 28.0) {
                *v = (*v - 0.1).max(0.0);
            }
            if appui(e, 594.0, 40.0 + k as f32 * 60.0, 36.0, 28.0) {
                *v = (*v + 0.1).min(1.0);
            }
        }
        if e.clic {
            if let Some(s) = e.souris {
                if s.x < 460.0 && s.y > 300.0 {
                    let i = ((s.x / 460.0) * 16.0) as usize;
                    self.sol[i.min(15)] = 1.0;
                }
            }
        }
        // l'air chaud monte et fait naître des nuages
        for i in 0..16 {
            self.sol[i] = (self.sol[i] - dt * 0.1).max(0.0);
            let thermique = self.chaleur * 0.5 + self.sol[i];
            if rnd() < dt * thermique * self.humidite * 0.6 {
                let x = (i as f32 + 0.5) * 460.0 / 16.0;
                match self.nuages.iter_mut().find(|n| (n.x - x).abs() < n.taille * 0.8) {
                    Some(n) => n.taille = (n.taille + 4.0 * (0.5 + self.humidite)).min(140.0),
                    None => self.nuages.push(Nuage { x, taille: 12.0, charge: 0.0 }),
                }
            }
        }
        for n in &mut self.nuages {
            n.x += (self.vent - 0.3) * 40.0 * dt;
            if n.taille > 60.0 {
                n.charge += dt * (n.taille / 140.0) * (0.5 + self.chaleur);
            }
            if self.vent > 0.7 {
                n.taille -= dt * 6.0;
            }
            if n.taille > 50.0 && rnd() < dt * n.taille / 60.0 * self.humidite {
                let grele = n.taille > 110.0 && self.chaleur > 0.6;
                self.gouttes.push((n.x + entre(-n.taille * 0.5, n.taille * 0.5), 140.0, grele));
                n.taille -= 0.4;
            }
        }
        let mut eclairs = vec![];
        for n in &mut self.nuages {
            if n.charge > 1.0 {
                n.charge = 0.0;
                let mut pts = vec![(n.x, 140.0)];
                let (mut x, mut y) = (n.x, 140.0);
                while y < 320.0 {
                    x += entre(-18.0, 18.0);
                    y += entre(15.0, 30.0);
                    pts.push((x, y.min(320.0)));
                }
                eclairs.push((pts, 0.25));
            }
        }
        self.total += eclairs.len() as i64;
        self.eclairs.extend(eclairs);
        for l in &mut self.eclairs {
            l.1 -= dt;
        }
        self.eclairs.retain(|l| l.1 > 0.0);
        self.nuages.retain(|n| n.taille > 5.0 && n.x > -80.0 && n.x < 540.0);
        for g in &mut self.gouttes {
            g.1 += dt * if g.2 { 260.0 } else { 200.0 };
            g.0 += (self.vent - 0.3) * 60.0 * dt;
        }
        self.gouttes.retain(|g| g.1 < 320.0);
    }
    fn dessiner(&self, t: &Toile) {
        let sombre = (self.nuages.iter().map(|n| n.taille).sum::<f32>() / 400.0).min(1.0);
        let flash = !self.eclairs.is_empty();
        let ciel = if flash { rgb(230, 230, 250) } else { Color32::from_rgb((140.0 - sombre * 90.0) as u8, (190.0 - sombre * 120.0) as u8, (240.0 - sombre * 140.0) as u8) };
        t.fond(ciel);
        t.rect(0.0, 320.0, 460.0, 80.0, rgb(90, 140, 70));
        for i in 0..16 {
            if self.sol[i] > 0.0 {
                let x = i as f32 * 460.0 / 16.0;
                t.rect(x, 316.0, 460.0 / 16.0, 6.0, Color32::from_rgba_unmultiplied(255, 120, 40, (self.sol[i] * 200.0) as u8));
            }
        }
        for g in &self.gouttes {
            if g.2 {
                t.rond(g.0, g.1, 2.5, Color32::WHITE);
            } else {
                t.trait_(g.0, g.1, g.0 - 1.0, g.1 + 6.0, 1.5, rgb(150, 180, 250));
            }
        }
        for n in &self.nuages {
            let gris_ = (240.0 - n.taille).clamp(70.0, 240.0) as u8;
            let c = gris(gris_);
            let r = n.taille * 0.35;
            let haut = 140.0 - n.taille * 0.9;
            t.rond(n.x, 130.0, r, c);
            t.rond(n.x - r * 0.9, 135.0, r * 0.8, c);
            t.rond(n.x + r * 0.9, 135.0, r * 0.8, c);
            if n.taille > 60.0 {
                t.poly(&[(n.x - r * 1.2, 128.0), (n.x + r * 1.2, 128.0), (n.x + r * 0.6, haut), (n.x - r * 0.6, haut)], c);
                if n.taille > 100.0 {
                    t.rect_rond(n.x - r * 1.6, haut - 10.0, r * 3.2, 14.0, 6.0, c);
                }
            }
        }
        for (pts, _) in &self.eclairs {
            t.ligne(pts, 3.0, rgb(255, 255, 200));
        }
        t.rect(460.0, 0.0, 180.0, H, rgb(30, 40, 60));
        for (k, (n, v)) in [("☀ Chaleur", self.chaleur), ("💧 Humidité", self.humidite), ("🌬 Vent", self.vent)].iter().enumerate() {
            let y = 40.0 + k as f32 * 60.0;
            t.texte(550.0, y - 10.0, n, 13.0, Color32::WHITE);
            bouton(t, 470.0, y, 36.0, 28.0, "−", true);
            t.jauge(512.0, y + 10.0, 76.0, 8.0, *v, rgb(250, 200, 80));
            bouton(t, 594.0, y, 36.0, 28.0, "+", true);
        }
        t.texte(550.0, 250.0, &format!("⚡ {} éclairs", self.total), 16.0, rgb(255, 240, 150));
        let aide = ["Chaud + humide = gros", "nuages. Clique le sol", "pour le chauffer. Trop", "de vent les défait."];
        for (k, l) in aide.iter().enumerate() {
            t.texte_g(470.0, 290.0 + k as f32 * 18.0, l, 11.0, gris(200));
        }
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Ville médiévale ----------------

const VW: usize = 12;
const VH: usize = 8;
const BATIMENTS: [(&str, &str, [u32; 3]); 8] = [
    // nom, dessin, coût (bois, pierre, or)
    ("Maison", "🏠", [20, 0, 0]),
    ("Champ", "🌾", [10, 0, 0]),
    ("Bûcheron", "🪓", [5, 0, 5]),
    ("Carrière", "⛏", [20, 0, 5]),
    ("Marché", "🏪", [40, 20, 0]),
    ("Caserne", "⚔", [30, 30, 20]),
    ("Rempart", "🧱", [0, 15, 0]),
    ("Église", "⛪", [50, 80, 50]),
];

pub struct Medieval {
    g: [[Option<usize>; VW]; VH],
    choix: usize,
    bois: f32,
    pierre: f32,
    or: f32,
    ble: f32,
    habitants: f32,
    jour: u32,
    minuterie: f32,
    message: String,
    record: i64,
}

impl Medieval {
    pub fn new() -> Self {
        let mut g = [[None; VW]; VH];
        g[3][5] = Some(usize::MAX); // le château
        Medieval { g, choix: 0, bois: 80.0, pierre: 20.0, or: 30.0, ble: 50.0, habitants: 10.0, jour: 1, minuterie: 5.0, message: "Seigneur, bâtissez votre ville !".into(), record: 10 }
    }
    fn compte(&self, b: usize) -> u32 {
        self.g.iter().flatten().filter(|c| **c == Some(b)).count() as u32
    }
}

impl Jeu for Medieval {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 5.0;
            self.jour += 1;
            let places = 10.0 + self.compte(0) as f32 * 6.0;
            self.bois += self.compte(2) as f32 * 6.0;
            self.pierre += self.compte(3) as f32 * 4.0;
            self.ble += self.compte(1) as f32 * 8.0 - self.habitants * 0.5;
            self.or += self.habitants * 0.2 * (1.0 + self.compte(4) as f32 * 0.5) + self.compte(7) as f32 * 2.0;
            if self.ble < 0.0 {
                self.habitants *= 0.9;
                self.ble = 0.0;
                self.message = "Famine ! Des habitants s'en vont".into();
            } else if self.habitants < places {
                self.habitants = (self.habitants + 1.0 + self.compte(7) as f32).min(places);
            }
            if self.jour % 12 == 0 {
                let pillards = self.jour as f32 * 1.5;
                let defense = self.compte(5) as f32 * 12.0 + self.compte(6) as f32 * 4.0 + 5.0;
                if defense >= pillards {
                    self.message = format!("⚔ {:.0} pillards repoussés par la garde !", pillards);
                } else {
                    self.or *= 0.5;
                    self.ble *= 0.5;
                    self.habitants *= 0.85;
                    // un bâtiment brûle
                    let mut v = vec![];
                    for y in 0..VH {
                        for x in 0..VW {
                            if matches!(self.g[y][x], Some(b) if b < 8) {
                                v.push((x, y));
                            }
                        }
                    }
                    if !v.is_empty() {
                        let (x, y) = v[de(v.len())];
                        self.g[y][x] = None;
                    }
                    self.message = format!("🔥 {:.0} pillards ont attaqué ! Construis des casernes et des remparts", pillards);
                }
            }
            self.record = self.record.max(self.habitants as i64);
        }
        for k in 0..8 {
            if appui(e, 470.0, 10.0 + k as f32 * 38.0, 160.0, 34.0) {
                self.choix = k;
            }
        }
        if e.clic {
            if let Some(s) = e.souris {
                let (x, y) = (((s.x - 10.0) / 37.0) as i32, ((s.y - 40.0) / 37.0) as i32);
                if s.x >= 10.0 && s.y >= 40.0 && (x as usize) < VW && (y as usize) < VH {
                    let (x, y) = (x as usize, y as usize);
                    if self.g[y][x].is_none() {
                        let [b, p, o] = BATIMENTS[self.choix].2;
                        if self.bois >= b as f32 && self.pierre >= p as f32 && self.or >= o as f32 {
                            self.bois -= b as f32;
                            self.pierre -= p as f32;
                            self.or -= o as f32;
                            self.g[y][x] = Some(self.choix);
                        } else {
                            self.message = "Pas assez de ressources".into();
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 170, 90));
        t.texte_g(10.0, 14.0, &format!("Jour {} · 👥 {:.0} · 🪵 {:.0} · 🪨 {:.0} · 🌾 {:.0} · 🪙 {:.0}", self.jour, self.habitants, self.bois, self.pierre, self.ble, self.or), 13.0, gris(20));
        for y in 0..VH {
            for x in 0..VW {
                let (px, py) = (10.0 + x as f32 * 37.0, 40.0 + y as f32 * 37.0);
                t.rect(px, py, 36.0, 36.0, rgb(130, 180, 100));
                match self.g[y][x] {
                    Some(usize::MAX) => {
                        t.rect(px + 4.0, py + 8.0, 28.0, 26.0, gris(150));
                        t.texte(px + 18.0, py + 18.0, "🏰", 24.0, Color32::WHITE);
                    }
                    Some(b) => {
                        if b == 1 {
                            t.rect(px + 2.0, py + 2.0, 32.0, 32.0, rgb(230, 200, 90));
                        }
                        t.texte(px + 18.0, py + 18.0, BATIMENTS[b].1, 22.0, Color32::WHITE);
                    }
                    None => {}
                }
            }
        }
        t.texte_g(10.0, 350.0, &format!("Prochaine attaque de pillards : jour {}", (self.jour / 12 + 1) * 12), 12.0, rgb(120, 30, 20));
        t.texte_g(10.0, 380.0, &self.message, 12.0, gris(20));
        t.rect(462.0, 0.0, 178.0, H, rgb(70, 55, 40));
        for (k, &(n, d, [b, p, o])) in BATIMENTS.iter().enumerate() {
            let y = 10.0 + k as f32 * 38.0;
            t.rect_rond(470.0, y, 160.0, 34.0, 5.0, if self.choix == k { rgb(240, 170, 60) } else { rgb(110, 90, 70) });
            t.texte_g(476.0, y + 11.0, &format!("{d} {n}"), 12.0, Color32::WHITE);
            t.texte_g(476.0, y + 26.0, &format!("🪵{b} 🪨{p} 🪙{o}"), 10.0, gris(220));
        }
    }
    fn score(&self) -> i64 {
        self.record
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Vie de chat ----------------

const COINS_CHAT: [(&str, &str, f32, f32); 6] = [
    ("Gamelle", "🥣", 60.0, 330.0),
    ("Panier", "🧺", 560.0, 330.0),
    ("Pelote", "🧶", 300.0, 340.0),
    ("Humain", "🧑", 420.0, 230.0),
    ("Litière", "🟫", 60.0, 200.0),
    ("Vase", "🏺", 220.0, 150.0),
];

pub struct Chat {
    x: f32,
    y: f32,
    besoins: [f32; 4], // faim, sommeil, jeu, câlins
    propre: f32,
    bonheur: f32,
    heure: f32,
    action: Option<(usize, f32)>,
    vase_tombe: f32,
    message: String,
    dir: f32,
}

impl Chat {
    pub fn new() -> Self {
        Chat { x: 300.0, y: 300.0, besoins: [0.6; 4], propre: 0.8, bonheur: 0.0, heure: 8.0, action: None, vase_tombe: 0.0, message: "Miaou ! Une nouvelle journée de chat commence".into(), dir: 1.0 }
    }
}

impl Jeu for Chat {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.heure = (self.heure + dt * 0.1) % 24.0;
        for b in &mut self.besoins {
            *b = (*b - dt * 0.012).max(0.0);
        }
        self.propre = (self.propre - dt * 0.008).max(0.0);
        self.vase_tombe = (self.vase_tombe - dt).max(0.0);
        let content = self.besoins.iter().sum::<f32>() / 4.0;
        self.bonheur += content * dt;
        if let Some((k, ref mut t)) = self.action {
            *t -= dt;
            match k {
                0 => self.besoins[0] = (self.besoins[0] + dt * 0.3).min(1.0),
                1 => self.besoins[1] = (self.besoins[1] + dt * 0.12).min(1.0),
                2 => self.besoins[2] = (self.besoins[2] + dt * 0.25).min(1.0),
                3 => self.besoins[3] = (self.besoins[3] + dt * 0.25).min(1.0),
                _ => self.propre = 1.0,
            }
            if *t <= 0.0 {
                self.action = None;
            }
            return;
        }
        let m = e.solo;
        let v = 150.0 * dt;
        if m.g {
            self.x -= v;
            self.dir = -1.0;
        }
        if m.d {
            self.x += v;
            self.dir = 1.0;
        }
        if m.h {
            self.y -= v;
        }
        if m.b {
            self.y += v;
        }
        self.x = self.x.clamp(20.0, 620.0);
        self.y = self.y.clamp(130.0, 360.0);
        if m.appui[4] {
            if let Some(k) = (0..6).find(|&k| dist((self.x, self.y), (COINS_CHAT[k].2, COINS_CHAT[k].3)) < 50.0) {
                match k {
                    0 => {
                        self.action = Some((0, 2.0));
                        self.message = "Crunch crunch, des croquettes !".into();
                    }
                    1 => {
                        self.action = Some((1, 5.0));
                        self.message = "Zzz… une bonne sieste".into();
                    }
                    2 => {
                        self.action = Some((2, 3.0));
                        self.message = "La pelote roule partout !".into();
                    }
                    3 => {
                        if self.propre < 0.3 {
                            self.message = "« Beurk, tu as besoin de la litière ! »".into();
                        } else {
                            self.action = Some((3, 3.0));
                            self.message = "Ronron… des caresses".into();
                        }
                    }
                    4 => {
                        self.action = Some((4, 2.0));
                        self.message = "Pfiou, c'est mieux".into();
                    }
                    _ => {
                        if self.vase_tombe == 0.0 {
                            self.vase_tombe = 8.0;
                            self.bonheur += 15.0;
                            self.besoins[3] = (self.besoins[3] - 0.3).max(0.0);
                            self.message = "CRAC ! Le vase est tombé. L'humain n'est pas content…".into();
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        let nuit = self.heure < 7.0 || self.heure > 21.0;
        t.fond(if nuit { rgb(50, 50, 90) } else { rgb(240, 225, 200) });
        t.rect(0.0, 120.0, L, 280.0, if nuit { rgb(80, 70, 70) } else { rgb(200, 160, 120) });
        t.rect(380.0, 20.0, 120.0, 80.0, if nuit { rgb(20, 20, 50) } else { rgb(170, 220, 250) });
        t.rect(160.0, 160.0, 120.0, 10.0, rgb(130, 90, 60));
        for (k, &(n, d, x, y)) in COINS_CHAT.iter().enumerate() {
            if k == 5 && self.vase_tombe > 0.0 {
                t.texte(x + 20.0, 175.0, "💥", 26.0, Color32::WHITE);
                continue;
            }
            t.texte(x, y - 6.0, d, 34.0, Color32::WHITE);
            t.texte(x, y + 22.0, n, 10.0, gris(50));
        }
        let (x, y) = (self.x, self.y);
        let c = rgb(240, 150, 60);
        t.rond(x, y, 16.0, c);
        t.rond(x + self.dir * 16.0, y - 12.0, 11.0, c);
        t.poly(&[(x + self.dir * 9.0, y - 18.0), (x + self.dir * 13.0, y - 30.0), (x + self.dir * 17.0, y - 20.0)], c);
        t.poly(&[(x + self.dir * 17.0, y - 20.0), (x + self.dir * 23.0, y - 30.0), (x + self.dir * 25.0, y - 17.0)], c);
        t.rond(x + self.dir * 20.0, y - 13.0, 2.0, gris(20));
        t.ligne(&[(x - self.dir * 14.0, y), (x - self.dir * 26.0, y - 10.0), (x - self.dir * 24.0, y - 24.0)], 4.0, c);
        if matches!(self.action, Some((1, _))) {
            t.texte(x, y - 40.0, "Zzz", 14.0, Color32::WHITE);
        }
        for (k, n) in ["🍗 Faim", "😴 Sommeil", "🧶 Jeu", "❤ Câlins"].iter().enumerate() {
            t.texte_g(10.0 + k as f32 * 125.0, 14.0, n, 11.0, if nuit { Color32::WHITE } else { gris(30) });
            t.jauge(10.0 + k as f32 * 125.0, 24.0, 110.0, 8.0, self.besoins[k], if self.besoins[k] < 0.25 { rgb(230, 60, 50) } else { rgb(90, 190, 90) });
        }
        t.texte_g(10.0, 50.0, &format!("{:02}h · bonheur {:.0}", self.heure as u32, self.bonheur), 12.0, if nuit { Color32::WHITE } else { gris(30) });
        t.texte_g(10.0, 385.0, &self.message, 12.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.bonheur as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Studio de jeux vidéo ----------------

const GENRES: [(&str, [f32; 4]); 6] = [
    // gameplay, graphismes, son, histoire : le bon dosage
    ("Plateforme", [0.45, 0.3, 0.15, 0.1]),
    ("Aventure", [0.2, 0.25, 0.15, 0.4]),
    ("Course", [0.4, 0.4, 0.15, 0.05]),
    ("Réflexion", [0.6, 0.15, 0.15, 0.1]),
    ("Musique", [0.3, 0.15, 0.5, 0.05]),
    ("Horreur", [0.2, 0.3, 0.3, 0.2]),
];
const THEMES: [&str; 8] = ["Pirates", "Espace", "Dinosaures", "Ninjas", "Cuisine", "Robots", "Fantômes", "Animaux"];
const AXES: [&str; 4] = ["Gameplay", "Graphismes", "Son", "Histoire"];

pub struct Studio {
    argent: f32,
    employes: u32,
    genre: usize,
    theme: usize,
    repartition: [u32; 4],
    avancement: Option<f32>,
    jeux: Vec<(String, f32, f32)>,
    message: String,
    ventes: f32,
    deja: Vec<(usize, usize)>,
}

impl Studio {
    pub fn new() -> Self {
        Studio { argent: 20000.0, employes: 1, genre: 0, theme: 0, repartition: [25; 4], avancement: None, jeux: vec![], message: "Choisis un genre et un thème, puis « Créer le jeu »".into(), ventes: 0.0, deja: vec![] }
    }
    fn note(&self) -> f32 {
        let total = self.repartition.iter().sum::<u32>().max(1) as f32;
        let ideal = GENRES[self.genre].1;
        let ecart: f32 = (0..4).map(|k| (self.repartition[k] as f32 / total - ideal[k]).abs()).sum();
        let base = (10.0 - ecart * 12.0).clamp(1.0, 10.0);
        let bonus_equipe = (self.employes as f32).sqrt() * 0.4;
        let deja = if self.deja.contains(&(self.genre, self.theme)) { 1.5 } else { 0.0 };
        (base + bonus_equipe - deja + entre(-0.8, 0.8)).clamp(1.0, 10.0)
    }
}

impl Jeu for Studio {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(ref mut a) = self.avancement {
            *a += dt * (0.05 + self.employes as f32 * 0.02);
            self.argent -= dt * self.employes as f32 * 60.0;
            if *a >= 1.0 {
                self.avancement = None;
                let note = self.note();
                let ventes = (note / 10.0).powi(3) * 200_000.0 * (1.0 + self.jeux.len() as f32 * 0.15) * entre(0.7, 1.3);
                let gain = ventes * 0.5;
                self.argent += gain;
                self.ventes += ventes;
                let nom = format!("{} {}", THEMES[self.theme], GENRES[self.genre].0);
                self.message = format!("« {nom} » est sorti ! Note {:.1}/10 · {:.0} ventes · +{}", note, ventes / 10.0, euros(gain));
                self.jeux.push((nom, note, ventes));
                self.deja.push((self.genre, self.theme));
            }
            return;
        }
        for k in 0..6 {
            if appui(e, 10.0 + (k % 3) as f32 * 100.0, 40.0 + (k / 3) as f32 * 34.0, 96.0, 30.0) {
                self.genre = k;
            }
        }
        for k in 0..8 {
            if appui(e, 10.0 + (k % 4) as f32 * 75.0, 130.0 + (k / 4) as f32 * 34.0, 71.0, 30.0) {
                self.theme = k;
            }
        }
        for k in 0..4 {
            let y = 220.0 + k as f32 * 34.0;
            if appui(e, 110.0, y, 30.0, 28.0) && self.repartition[k] >= 5 {
                self.repartition[k] -= 5;
            }
            if appui(e, 270.0, y, 30.0, 28.0) {
                self.repartition[k] += 5;
            }
        }
        if appui(e, 330.0, 330.0, 140.0, 50.0) && self.argent > 0.0 {
            self.avancement = Some(0.0);
            self.message = "Développement en cours…".into();
        }
        if appui(e, 480.0, 330.0, 150.0, 50.0) && self.argent >= 15000.0 {
            self.argent -= 15000.0;
            self.employes += 1;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 50));
        t.texte_g(10.0, 24.0, "Genre", 13.0, Color32::WHITE);
        for (k, (n, _)) in GENRES.iter().enumerate() {
            bouton(t, 10.0 + (k % 3) as f32 * 100.0, 40.0 + (k / 3) as f32 * 34.0, 96.0, 30.0, n, self.genre == k);
        }
        t.texte_g(10.0, 118.0, "Thème", 13.0, Color32::WHITE);
        for (k, n) in THEMES.iter().enumerate() {
            bouton(t, 10.0 + (k % 4) as f32 * 75.0, 130.0 + (k / 4) as f32 * 34.0, 71.0, 30.0, n, self.theme == k);
        }
        let total = self.repartition.iter().sum::<u32>().max(1) as f32;
        for (k, n) in AXES.iter().enumerate() {
            let y = 220.0 + k as f32 * 34.0;
            t.texte_g(10.0, y + 14.0, n, 12.0, Color32::WHITE);
            bouton(t, 110.0, y, 30.0, 28.0, "−", true);
            t.jauge(146.0, y + 8.0, 118.0, 12.0, self.repartition[k] as f32 / total, rgb(120, 180, 250));
            bouton(t, 270.0, y, 30.0, 28.0, "+", true);
        }
        if let Some(a) = self.avancement {
            t.texte(400.0, 320.0, "En développement…", 13.0, Color32::WHITE);
            t.jauge(330.0, 335.0, 300.0, 16.0, a, rgb(120, 230, 140));
        } else {
            bouton(t, 330.0, 330.0, 140.0, 50.0, "🚀 Créer le jeu", true);
            bouton(t, 480.0, 330.0, 150.0, 50.0, "Embaucher (15 000 €)", self.argent >= 15000.0);
        }
        t.texte_g(330.0, 24.0, &format!("{} · {} employé(s)", euros(self.argent), self.employes), 14.0, rgb(255, 230, 150));
        t.texte_g(330.0, 50.0, "Mes jeux :", 13.0, Color32::WHITE);
        for (i, (n, note, v)) in self.jeux.iter().rev().take(10).enumerate() {
            t.texte_g(335.0, 72.0 + i as f32 * 20.0, &format!("{n} · {note:.1}/10 · {:.0} ventes", v / 10.0), 11.0, if *note >= 8.0 { rgb(140, 240, 140) } else { gris(210) });
        }
        t.texte_g(10.0, 385.0, &self.message, 12.0, rgb(255, 230, 150));
    }
    fn score(&self) -> i64 {
        (self.ventes / 10.0) as i64
    }
    fn fini(&self) -> bool {
        self.argent < -20000.0
    }
}
