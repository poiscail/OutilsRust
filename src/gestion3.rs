//! Salle de gestion, jeux 3 : fusée, écurie, forêt sur 100 ans, parc aquatique, tracteur, bibliothèque, élevage de
//! dragons, festival de musique, traversée en voilier, écurie de course, métro, boutique de vêtements.
use crate::arcade::*;
use crate::casse1::bravo;
use crate::gestion1::{appui, bouton, euros};
use eframe::egui::Color32;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🚀 Fusée", aide: "Construis ta fusée (étages, moteurs, réservoirs), puis lance-la. Q/D ou ◀ ▶ pour l'incliner, Espace pour larguer l'étage vide. Vise l'orbite !", creer: || Box::new(Fusee::new()) },
        Def { nom: "🐴 Écurie de chevaux", aide: "Chaque jour, choisis une activité pour chaque cheval. Le dimanche, ils courent pour gagner des prix.", creer: || Box::new(Ecurie::new()) },
        Def { nom: "🌳 Forêt sur 100 ans", aide: "Regarde la forêt pousser année après année. Plante (clic) l'espèce choisie, coupe (clic droit) pour le bois. Gare aux incendies.", creer: || Box::new(Foret::new()) },
        Def { nom: "🏊 Parc aquatique", aide: "Construis des attractions et embauche des maîtres-nageurs. Les visiteurs viennent surtout quand il fait beau.", creer: || Box::new(ParcAquatique::new()) },
        Def { nom: "🚜 Tracteur", aide: "◀ ▶ pour tourner, ▲ ▼ pour avancer et reculer. Laboure tout le champ, puis sème, puis récolte quand le blé est doré.", creer: || Box::new(Tracteur::new()) },
        Def { nom: "📚 Bibliothèque", aide: "Clique un lecteur puis le rayon du genre qu'il cherche pour lui prêter un livre. Range les livres rendus. Achète ce qui manque.", creer: || Box::new(Bibliotheque::new()) },
        Def { nom: "🐉 Élevage de dragons", aide: "Nourris tes dragons, croise-en deux pour obtenir un œuf, et découvre les 10 espèces. Les dragons rapportent de l'or.", creer: || Box::new(Dragons::new()) },
        Def { nom: "🎸 Festival de musique", aide: "Engage des groupes pour les 6 créneaux, règle le prix et les services, puis lance le festival.", creer: || Box::new(Festival::new()) },
        Def { nom: "⛵ Traversée de l'Atlantique", aide: "◀ ▶ pour changer de cap. ▲ ▼ pour hisser ou réduire la voile (réduis dans les tempêtes). Rejoins les Antilles le plus vite possible.", creer: || Box::new(Voilier::new()) },
        Def { nom: "🏎 Écurie de Formule 1", aide: "Améliore la voiture entre les courses, choisis les pneus et le tour de l'arrêt au stand, puis regarde la course.", creer: || Box::new(F1::new()) },
        Def { nom: "🚇 Métro", aide: "Ajoute ou retire des rames, clique une rame pour la retenir ou la relâcher. Évite les quais bondés et les rames trop proches.", creer: || Box::new(Metro::new()) },
        Def { nom: "👕 Boutique de vêtements", aide: "Commande les vêtements de la saison, choisis la vitrine et lance les soldes au bon moment.", creer: || Box::new(Vetements::new()) },
    ]
}

// ---------------- Fusée ----------------

#[derive(Clone, Copy)]
struct Etage {
    moteur: u8,
    reservoir: u8,
}

const MOTEURS: [(&str, f32, f32, f32); 3] = [("petit", 60.0, 1.0, 300.0), ("moyen", 180.0, 2.5, 800.0), ("gros", 450.0, 6.0, 2000.0)]; // poussée (kN), masse (t), prix
const RESERVOIRS: [(&str, f32, f32); 3] = [("petit", 4.0, 200.0), ("moyen", 10.0, 500.0), ("gros", 24.0, 1200.0)]; // carburant (t), prix
const MISSIONS: [(&str, f32, f32); 4] = [("Monter à 10 km", 10_000.0, 0.0), ("Atteindre 50 km", 50_000.0, 0.0), ("Toucher l'espace (100 km)", 100_000.0, 0.0), ("Se mettre en orbite", 80_000.0, 2300.0)];

pub struct Fusee {
    etages: Vec<Etage>,
    vol: bool,
    actif: usize,
    carburant: Vec<f32>,
    x: f32,
    alt: f32,
    vx: f32,
    vy: f32,
    angle: f32,
    mission: usize,
    reussies: i64,
    resultat: Option<bool>,
    trace: Vec<(f32, f32)>,
    budget: f32,
}

impl Fusee {
    pub fn new() -> Self {
        Fusee { etages: vec![Etage { moteur: 0, reservoir: 0 }], vol: false, actif: 0, carburant: vec![], x: 0.0, alt: 0.0, vx: 0.0, vy: 0.0, angle: 0.0, mission: 0, reussies: 0, resultat: None, trace: vec![], budget: 2000.0 }
    }
    fn prix(&self) -> f32 {
        self.etages.iter().map(|e| MOTEURS[e.moteur as usize].3 + RESERVOIRS[e.reservoir as usize].2).sum()
    }
    fn masse(&self) -> f32 {
        let mut m = 1.0; // la capsule
        for (k, e) in self.etages.iter().enumerate().skip(self.actif) {
            m += MOTEURS[e.moteur as usize].2 + RESERVOIRS[e.reservoir as usize].1 * 0.12 + self.carburant.get(k).copied().unwrap_or(0.0);
        }
        m
    }
}

impl Jeu for Fusee {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(ok) = self.resultat {
            if e.clic {
                if ok {
                    self.mission = (self.mission + 1).min(MISSIONS.len() - 1);
                    self.budget += 1500.0;
                }
                self.resultat = None;
                self.vol = false;
            }
            return;
        }
        if !self.vol {
            for (k, et) in self.etages.clone().iter().enumerate() {
                let y = 60.0 + k as f32 * 70.0;
                if appui(e, 330.0, y, 140.0, 28.0) {
                    self.etages[k].moteur = (et.moteur + 1) % 3;
                }
                if appui(e, 330.0, y + 32.0, 140.0, 28.0) {
                    self.etages[k].reservoir = (et.reservoir + 1) % 3;
                }
            }
            if appui(e, 490.0, 60.0, 140.0, 30.0) && self.etages.len() < 3 {
                self.etages.insert(0, Etage { moteur: 1, reservoir: 1 });
            }
            if appui(e, 490.0, 96.0, 140.0, 30.0) && self.etages.len() > 1 {
                self.etages.remove(0);
            }
            if appui(e, 490.0, 300.0, 140.0, 50.0) && self.prix() <= self.budget {
                self.vol = true;
                self.actif = 0;
                self.carburant = self.etages.iter().map(|e| RESERVOIRS[e.reservoir as usize].1).collect();
                self.x = 0.0;
                self.alt = 0.0;
                self.vx = 0.0;
                self.vy = 0.0;
                self.angle = 0.0;
                self.trace.clear();
            }
            return;
        }
        // le vol (le temps passe 10 fois plus vite)
        let pas = dt * 10.0;
        let m = e.solo;
        if m.g {
            self.angle -= dt * 0.6;
        }
        if m.d {
            self.angle += dt * 0.6;
        }
        self.angle = self.angle.clamp(-0.3, 1.57);
        if m.appui[4] && self.actif + 1 < self.etages.len() {
            self.actif += 1;
        }
        let et = self.etages[self.actif];
        let mut poussee = 0.0;
        if self.carburant[self.actif] > 0.0 {
            poussee = MOTEURS[et.moteur as usize].1;
            self.carburant[self.actif] -= pas * poussee / 300.0;
        } else if self.actif + 1 < self.etages.len() && self.alt > 0.0 {
            // largage automatique d'un étage vide après un moment
        }
        let masse = self.masse();
        let a = poussee / masse;
        let densite = (-self.alt / 8000.0).exp();
        let v = (self.vx * self.vx + self.vy * self.vy).sqrt();
        let frein = densite * v * v * 0.00002 / masse;
        let gravite = 9.81 * (1.0 - (self.vx / 2400.0).powi(2)).max(0.0);
        self.vx += (a * self.angle.sin() - frein * self.vx / v.max(1.0)) * pas;
        self.vy += (a * self.angle.cos() - gravite - frein * self.vy / v.max(1.0)) * pas;
        self.x += self.vx * pas;
        self.alt += self.vy * pas;
        if self.trace.last().is_none_or(|p| (p.0 - self.x).abs() + (p.1 - self.alt).abs() > 500.0) {
            self.trace.push((self.x, self.alt));
        }
        let (_, but, vitesse) = MISSIONS[self.mission];
        if self.alt >= but && self.vx >= vitesse {
            self.resultat = Some(true);
            self.reussies += 1;
        } else if self.alt < 0.0 {
            self.resultat = Some(false);
        } else if self.carburant.iter().all(|c| *c <= 0.0) && self.vy < 0.0 {
            self.resultat = Some(false);
        }
    }
    fn dessiner(&self, t: &Toile) {
        if !self.vol {
            t.fond(rgb(25, 30, 50));
            t.texte_g(20.0, 20.0, &format!("Mission : {}", MISSIONS[self.mission].0), 15.0, rgb(255, 220, 120));
            // dessin de la fusée
            let mut y = 330.0;
            for e in self.etages.iter().rev() {
                let h = 20.0 + RESERVOIRS[e.reservoir as usize].1 * 2.5;
                let w = 20.0 + e.moteur as f32 * 8.0;
                y -= h;
                t.rect(150.0 - w / 2.0, y, w, h, gris(230));
                t.poly(&[(150.0 - w / 2.0, y + h), (150.0 + w / 2.0, y + h), (150.0 + w / 3.0, y + h + 10.0), (150.0 - w / 3.0, y + h + 10.0)], gris(90));
                y -= 10.0;
            }
            t.poly(&[(140.0, y + 10.0), (160.0, y + 10.0), (150.0, y - 15.0)], rgb(220, 60, 50));
            t.rect(60.0, 340.0, 180.0, 10.0, gris(110));
            for (k, et) in self.etages.iter().enumerate() {
                let yy = 60.0 + k as f32 * 70.0;
                t.texte_g(250.0, yy + 14.0, &format!("Étage {}", self.etages.len() - k), 12.0, Color32::WHITE);
                bouton(t, 330.0, yy, 140.0, 28.0, &format!("Moteur {}", MOTEURS[et.moteur as usize].0), true);
                bouton(t, 330.0, yy + 32.0, 140.0, 28.0, &format!("Réservoir {}", RESERVOIRS[et.reservoir as usize].0), true);
            }
            bouton(t, 490.0, 60.0, 140.0, 30.0, "+ Étage", self.etages.len() < 3);
            bouton(t, 490.0, 96.0, 140.0, 30.0, "− Étage", self.etages.len() > 1);
            t.texte(560.0, 200.0, &format!("Prix : {}", euros(self.prix())), 14.0, Color32::WHITE);
            t.texte(560.0, 225.0, &format!("Budget : {}", euros(self.budget)), 14.0, rgb(255, 230, 150));
            bouton(t, 490.0, 300.0, 140.0, 50.0, "🚀 Lancer !", self.prix() <= self.budget);
            t.texte_g(20.0, 380.0, "Clique sur un moteur ou un réservoir pour le changer.", 12.0, gris(200));
            return;
        }
        let haut = (self.alt / 100_000.0).min(1.0);
        t.fond(Color32::from_rgb((120.0 * (1.0 - haut)) as u8, (180.0 * (1.0 - haut)) as u8, (240.0 * (1.0 - haut) + 20.0) as u8));
        // vue de côté, l'échelle s'adapte
        let echelle = (self.alt.max(self.x.abs()).max(2000.0) * 1.3) / 380.0;
        let sol_y = 380.0;
        t.rect(0.0, sol_y, L, 20.0, rgb(80, 140, 70));
        for w in self.trace.windows(2) {
            t.trait_(40.0 + w[0].0 / echelle, sol_y - w[0].1 / echelle, 40.0 + w[1].0 / echelle, sol_y - w[1].1 / echelle, 1.5, rgb(255, 230, 120));
        }
        let (px, py) = (40.0 + self.x / echelle, sol_y - self.alt / echelle);
        let (s, c) = self.angle.sin_cos();
        t.trait_(px - s * 10.0, py + c * 10.0, px + s * 10.0, py - c * 10.0, 5.0, Color32::WHITE);
        if self.carburant.get(self.actif).is_some_and(|c| *c > 0.0) {
            t.trait_(px - s * 10.0, py + c * 10.0, px - s * 20.0, py + c * 20.0, 4.0, rgb(255, 150, 40));
        }
        t.texte_g(10.0, 14.0, &format!("Altitude {:.1} km · vitesse ↑ {:.0} m/s → {:.0} m/s", self.alt / 1000.0, self.vy, self.vx), 13.0, Color32::WHITE);
        t.texte_g(10.0, 32.0, &format!("Étage {} · carburant {:.1} t · {}", self.etages.len() - self.actif, self.carburant.get(self.actif).copied().unwrap_or(0.0).max(0.0), MISSIONS[self.mission].0), 12.0, gris(220));
        if let Some(ok) = self.resultat {
            bravo(t, if ok { "Mission réussie ! Clique pour la suivante (+1500 € de budget)" } else { "Mission ratée. Clique pour revoir ta fusée" });
        }
    }
    fn score(&self) -> i64 {
        self.reussies
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Écurie de chevaux ----------------

const NOMS_CHEVAUX: [&str; 16] = ["Tornade", "Biscuit", "Éclair", "Caramel", "Pégase", "Noisette", "Sirocco", "Praline", "Galopin", "Tempête", "Réglisse", "Comète", "Sultan", "Vanille", "Zéphyr", "Brindille"];
const ACTIVITES: [&str; 4] = ["🏃 Entraîner", "🌲 Balade", "🪮 Soins", "😴 Repos"];

struct Cheval {
    nom: &'static str,
    vitesse: f32,
    endurance: f32,
    moral: f32,
    fatigue: f32,
    activite: usize,
}

pub struct Ecurie {
    chevaux: Vec<Cheval>,
    jour: u32,
    argent: f32,
    course: Option<(Vec<(String, f32, f32, bool)>, f32)>,
    message: String,
    victoires: i64,
}

fn nouveau_cheval(niveau: f32, pris: &[&str]) -> Cheval {
    let libres: Vec<&&str> = NOMS_CHEVAUX.iter().filter(|n| !pris.contains(n)).collect();
    Cheval { nom: libres[de(libres.len())], vitesse: niveau + entre(-8.0, 8.0), endurance: niveau + entre(-8.0, 8.0), moral: 70.0, fatigue: 0.0, activite: 0 }
}

impl Ecurie {
    pub fn new() -> Self {
        Ecurie { chevaux: vec![nouveau_cheval(40.0, &[]), nouveau_cheval(40.0, &["Tornade"])], jour: 1, argent: 500.0, course: None, message: "Choisis les activités du jour, puis « Jour suivant »".into(), victoires: 0 }
    }
    fn jour_semaine(&self) -> &'static str {
        ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"][((self.jour - 1) % 7) as usize]
    }
}

impl Jeu for Ecurie {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some((ref mut coureurs, ref mut temps)) = self.course {
            *temps += dt;
            for c in coureurs.iter_mut() {
                c.2 += c.1 * dt * entre(0.8, 1.2);
            }
            if coureurs.iter().any(|c| c.2 >= 1.0) && *temps > 1.0 && e.clic {
                self.course = None;
            }
            return;
        }
        for (i, c) in self.chevaux.iter_mut().enumerate() {
            for k in 0..4 {
                if appui(e, 220.0 + k as f32 * 100.0, 40.0 + i as f32 * 80.0, 96.0, 30.0) {
                    c.activite = k;
                }
            }
        }
        if appui(e, 470.0, 350.0, 160.0, 40.0) {
            self.argent -= self.chevaux.len() as f32 * 15.0;
            for c in &mut self.chevaux {
                match c.activite {
                    0 => {
                        let gain = (1.5 - c.fatigue / 60.0).max(0.0) * (c.moral / 70.0);
                        c.vitesse = (c.vitesse + gain).min(100.0);
                        c.fatigue += 20.0;
                        c.moral -= 4.0;
                    }
                    1 => {
                        c.endurance = (c.endurance + 1.0 * (c.moral / 70.0)).min(100.0);
                        c.fatigue += 8.0;
                        c.moral += 3.0;
                    }
                    2 => {
                        c.moral += 12.0;
                        self.argent -= 10.0;
                    }
                    _ => {
                        c.fatigue -= 35.0;
                        c.moral += 2.0;
                    }
                }
                c.fatigue = c.fatigue.clamp(0.0, 100.0);
                c.moral = c.moral.clamp(0.0, 100.0);
            }
            self.jour += 1;
            if self.jour_semaine() == "dimanche" {
                // la course
                let mut coureurs: Vec<(String, f32, f32, bool)> = self.chevaux.iter().map(|c| (c.nom.to_string(), (c.vitesse * 0.6 + c.endurance * 0.4) * (1.0 - c.fatigue / 200.0) * (0.8 + c.moral / 500.0), 0.0, true)).collect();
                let niveau = 40.0 + self.jour as f32 * 0.3;
                for _ in 0..(6 - coureurs.len().min(5)) {
                    coureurs.push((NOMS_CHEVAUX[de(16)].to_string(), niveau + entre(-10.0, 10.0), 0.0, false));
                }
                for c in &mut coureurs {
                    c.1 = c.1 / 100.0 * 0.25;
                }
                let mut ordre: Vec<usize> = (0..coureurs.len()).collect();
                ordre.sort_by(|a, b| coureurs[*b].1.total_cmp(&coureurs[*a].1));
                let gagnant = ordre[0];
                if coureurs[gagnant].3 {
                    self.victoires += 1;
                    self.argent += 800.0;
                    self.message = format!("🏆 {} gagne la course ! +800 €", coureurs[gagnant].0);
                } else {
                    let rang = ordre.iter().position(|&i| coureurs[i].3).unwrap_or(9);
                    if rang < 3 {
                        self.argent += [800.0, 400.0, 200.0][rang];
                    }
                    self.message = format!("Ton meilleur cheval finit {}e", rang + 1);
                }
                self.course = Some((coureurs, 0.0));
            } else {
                self.message = format!("C'est {}", self.jour_semaine());
            }
        }
        if appui(e, 470.0, 300.0, 160.0, 40.0) && self.argent >= 1500.0 && self.chevaux.len() < 4 {
            self.argent -= 1500.0;
            let pris: Vec<&str> = self.chevaux.iter().map(|c| c.nom).collect();
            self.chevaux.push(nouveau_cheval(45.0 + self.jour as f32 * 0.2, &pris));
        }
    }
    fn dessiner(&self, t: &Toile) {
        if let Some((ref coureurs, _)) = self.course {
            t.fond(rgb(120, 180, 90));
            for (i, c) in coureurs.iter().enumerate() {
                let y = 40.0 + i as f32 * 55.0;
                t.rect(0.0, y + 20.0, L, 2.0, Color32::WHITE);
                let x = 20.0 + c.2.min(1.0) * 560.0;
                t.rect_rond(x, y, 40.0, 18.0, 6.0, if c.3 { rgb(120, 70, 30) } else { rgb(90, 80, 70) });
                t.rond(x + 42.0, y - 2.0, 7.0, if c.3 { rgb(120, 70, 30) } else { rgb(90, 80, 70) });
                t.texte_g(x - 4.0, y - 8.0, &c.0, 11.0, if c.3 { rgb(255, 240, 120) } else { Color32::WHITE });
            }
            t.rect(600.0, 30.0, 4.0, 340.0, rgb(240, 40, 40));
            t.texte(320.0, 385.0, &format!("{} · clique pour revenir à l'écurie", self.message), 13.0, Color32::WHITE);
            return;
        }
        t.fond(rgb(200, 170, 120));
        for (i, c) in self.chevaux.iter().enumerate() {
            let y = 40.0 + i as f32 * 80.0;
            t.rect_rond(10.0, y - 6.0, 620.0, 74.0, 8.0, Color32::from_white_alpha(80));
            t.texte_g(20.0, y + 6.0, &format!("🐴 {}", c.nom), 14.0, gris(20));
            for (k, (n, v)) in [("vitesse", c.vitesse), ("endurance", c.endurance), ("moral", c.moral), ("fatigue", c.fatigue)].iter().enumerate() {
                t.texte_g(20.0 + (k % 2) as f32 * 95.0, y + 26.0 + (k / 2) as f32 * 18.0, &format!("{n} {:.0}", v), 10.0, gris(40));
            }
            for (k, a) in ACTIVITES.iter().enumerate() {
                bouton(t, 220.0 + k as f32 * 100.0, y, 96.0, 30.0, a, c.activite == k);
            }
        }
        t.texte_g(10.0, 14.0, &format!("Jour {} ({}) · {} · {} victoires", self.jour, self.jour_semaine(), euros(self.argent), self.victoires), 13.0, gris(20));
        bouton(t, 470.0, 300.0, 160.0, 40.0, "Acheter un cheval 1500 €", self.argent >= 1500.0 && self.chevaux.len() < 4);
        bouton(t, 470.0, 350.0, 160.0, 40.0, "Jour suivant ▶", true);
        t.texte_g(10.0, 385.0, &self.message, 12.0, gris(20));
    }
    fn score(&self) -> i64 {
        self.victoires
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Forêt sur 100 ans ----------------

const FW: usize = 40;
const FH: usize = 22;
const ESSENCES: [(&str, Color32, f32, u32, f32); 4] = [
    // nom, couleur, croissance, âge maximal, tolérance à l'ombre
    ("Bouleau", Color32::from_rgb(170, 220, 90), 1.0, 60, 0.1),
    ("Pin", Color32::from_rgb(40, 110, 70), 0.7, 150, 0.3),
    ("Chêne", Color32::from_rgb(70, 140, 50), 0.4, 400, 0.5),
    ("Hêtre", Color32::from_rgb(110, 170, 60), 0.5, 250, 0.9),
];

#[derive(Clone, Copy)]
struct Arbre {
    essence: usize,
    age: u32,
    taille: f32,
}

pub struct Foret {
    g: Vec<Option<Arbre>>,
    feu: Vec<f32>,
    annee: u32,
    minuterie: f32,
    choix: usize,
    bois: i64,
    message: String,
}

impl Foret {
    pub fn new() -> Self {
        let mut g = vec![None; FW * FH];
        for _ in 0..30 {
            g[de(FW * FH)] = Some(Arbre { essence: de(4), age: 0, taille: 0.1 });
        }
        Foret { g, feu: vec![0.0; FW * FH], annee: 0, minuterie: 0.5, choix: 2, bois: 0, message: "Année 0 : une prairie avec quelques jeunes pousses".into() }
    }
    fn voisins(i: usize) -> Vec<usize> {
        let (x, y) = ((i % FW) as i32, (i / FW) as i32);
        let mut v = vec![];
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && (nx as usize) < FW && (ny as usize) < FH {
                v.push(ny as usize * FW + nx as usize);
            }
        }
        v
    }
}

impl Jeu for Foret {
    fn maj(&mut self, dt: f32, e: &Entree) {
        for k in 0..4 {
            if appui(e, 10.0 + k as f32 * 105.0, 364.0, 100.0, 30.0) {
                self.choix = k;
            }
        }
        let (cw, ch) = (L / FW as f32, 340.0 / FH as f32);
        if let Some(s) = e.souris {
            if s.y > 20.0 && s.y < 360.0 {
                let i = ((s.y - 20.0) / ch) as usize * FW + (s.x / cw) as usize;
                if i < FW * FH {
                    if e.clic && self.g[i].is_none() {
                        self.g[i] = Some(Arbre { essence: self.choix, age: 0, taille: 0.1 });
                    }
                    if e.clic_droit {
                        if let Some(a) = self.g[i] {
                            self.bois += (a.taille * 10.0) as i64;
                            self.g[i] = None;
                        }
                    }
                }
            }
        }
        // le feu se propage vite
        let mut nouveaux = vec![];
        for i in 0..FW * FH {
            if self.feu[i] > 0.0 {
                self.feu[i] -= dt;
                if self.feu[i] <= 0.0 {
                    self.feu[i] = 0.0;
                    self.g[i] = None;
                } else if rnd() < dt * 3.0 {
                    for v in Self::voisins(i) {
                        if self.g[v].is_some() && self.feu[v] == 0.0 && rnd() < 0.5 {
                            nouveaux.push(v);
                        }
                    }
                }
            }
        }
        for v in nouveaux {
            self.feu[v] = 0.6;
        }
        self.minuterie -= dt;
        if self.minuterie > 0.0 {
            return;
        }
        self.minuterie = 0.5;
        self.annee += 1;
        let ancien = self.g.clone();
        for i in 0..FW * FH {
            match ancien[i] {
                Some(mut a) => {
                    let (_, _, pousse, age_max, ombre) = ESSENCES[a.essence];
                    let voisins_grands = Self::voisins(i).iter().filter(|&&v| ancien[v].is_some_and(|b| b.taille > a.taille + 0.3)).count() as f32;
                    let lumiere = 1.0 - voisins_grands * 0.25 * (1.0 - ombre);
                    a.age += 1;
                    a.taille = (a.taille + pousse * 0.05 * lumiere.max(0.0)).min(1.0 + pousse * 0.3);
                    if a.age > age_max || (lumiere < 0.3 && rnd() < 0.08) {
                        self.g[i] = None;
                    } else {
                        self.g[i] = Some(a);
                        // graines
                        if a.age > 8 && rnd() < 0.25 {
                            let v = Self::voisins(i);
                            let c = v[de(v.len())];
                            if self.g[c].is_none() && rnd() < 0.5 {
                                self.g[c] = Some(Arbre { essence: a.essence, age: 0, taille: 0.1 });
                            }
                        }
                    }
                }
                None => {
                    if rnd() < 0.002 {
                        self.g[i] = Some(Arbre { essence: 0, age: 0, taille: 0.1 }); // les bouleaux arrivent avec le vent
                    }
                }
            }
        }
        if rnd() < 0.03 {
            let i = de(FW * FH);
            if self.g[i].is_some() {
                self.feu[i] = 0.6;
                self.message = format!("Année {} : la foudre a déclenché un incendie !", self.annee);
            }
        }
        if self.annee % 10 == 0 {
            let compte: Vec<usize> = (0..4).map(|k| self.g.iter().flatten().filter(|a| a.essence == k).count()).collect();
            self.message = format!("Année {} : {} bouleaux, {} pins, {} chênes, {} hêtres", self.annee, compte[0], compte[1], compte[2], compte[3]);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(150, 190, 110));
        let (cw, ch) = (L / FW as f32, 340.0 / FH as f32);
        for i in 0..FW * FH {
            let (x, y) = ((i % FW) as f32 * cw, 20.0 + (i / FW) as f32 * ch);
            if let Some(a) = self.g[i] {
                let r = (cw * 0.5 * a.taille.min(1.2)).max(2.0);
                t.rond(x + cw / 2.0, y + ch / 2.0, r, ESSENCES[a.essence].1);
            }
            if self.feu[i] > 0.0 {
                t.rond(x + cw / 2.0, y + ch / 2.0, cw * 0.6, rgb(250, 120, 30));
            }
        }
        t.texte_g(6.0, 10.0, &format!("Année {} · bois récolté {}", self.annee, self.bois), 12.0, gris(20));
        t.texte_g(300.0, 10.0, &self.message, 11.0, gris(20));
        for (k, &(n, c, ..)) in ESSENCES.iter().enumerate() {
            t.rect_rond(10.0 + k as f32 * 105.0, 364.0, 100.0, 30.0, 6.0, if self.choix == k { rgb(250, 200, 80) } else { gris(240) });
            t.rond(25.0 + k as f32 * 105.0, 379.0, 7.0, c);
            t.texte(68.0 + k as f32 * 105.0, 379.0, n, 12.0, gris(30));
        }
        if self.annee >= 100 {
            t.texte(530.0, 379.0, "🎉 100 ans !", 14.0, gris(20));
        }
    }
    fn score(&self) -> i64 {
        self.g.iter().flatten().count() as i64 + self.bois
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Parc aquatique ----------------

const ATTRACTIONS: [(&str, &str, f32, f32); 6] = [
    ("Pataugeoire", "🦆", 2000.0, 8.0),
    ("Toboggan", "🛝", 6000.0, 20.0),
    ("Piscine à vagues", "🌊", 12000.0, 35.0),
    ("Rivière lente", "🛟", 8000.0, 22.0),
    ("Plongeoir", "🤿", 5000.0, 15.0),
    ("Grand huit aquatique", "🎢", 25000.0, 60.0),
];

pub struct ParcAquatique {
    construites: [u32; 6],
    maitres_nageurs: u32,
    billet: f32,
    argent: f32,
    jour: u32,
    meteo: (&'static str, f32),
    minuterie: f32,
    visiteurs: u32,
    total: i64,
    message: String,
    baigneurs: Vec<(f32, f32, f32)>,
}

impl ParcAquatique {
    pub fn new() -> Self {
        ParcAquatique { construites: [1, 0, 0, 0, 0, 0], maitres_nageurs: 1, billet: 15.0, argent: 10000.0, jour: 1, meteo: ("☀", 1.0), minuterie: 6.0, visiteurs: 0, total: 0, message: "Le parc ouvre !".into(), baigneurs: vec![] }
    }
}

impl Jeu for ParcAquatique {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        for b in &mut self.baigneurs {
            b.0 += b.2 * dt;
            if b.0 < 10.0 || b.0 > 440.0 {
                b.2 = -b.2;
            }
        }
        let voulu = (self.visiteurs / 20).min(60) as usize;
        if self.baigneurs.len() < voulu {
            self.baigneurs.push((entre(20.0, 430.0), entre(60.0, 330.0), entre(-30.0, 30.0)));
        } else if self.baigneurs.len() > voulu {
            self.baigneurs.pop();
        }
        if self.minuterie <= 0.0 {
            self.minuterie = 6.0;
            self.jour += 1;
            let r = rnd();
            self.meteo = if r < 0.5 { ("☀", 1.0) } else if r < 0.75 { ("⛅", 0.6) } else if r < 0.9 { ("🌧", 0.2) } else { ("🔥 canicule", 1.5) };
            let attrait: f32 = (0..6).map(|k| self.construites[k] as f32 * ATTRACTIONS[k].3).sum();
            let prix = (25.0 / self.billet).clamp(0.2, 1.8);
            self.visiteurs = (attrait * 12.0 * self.meteo.1 * prix * entre(0.8, 1.2)) as u32;
            let besoin = (self.visiteurs as f32 / 300.0).ceil() as u32;
            let mut recette = self.visiteurs as f32 * self.billet;
            if self.maitres_nageurs < besoin {
                recette *= 0.5;
                self.message = format!("⚠ Pas assez de maîtres-nageurs ({} sur {}) : bassins fermés à moitié", self.maitres_nageurs, besoin);
            } else {
                self.message = format!("Jour {} {} : {} visiteurs", self.jour, self.meteo.0, self.visiteurs);
            }
            let couts = self.maitres_nageurs as f32 * 120.0 + self.construites.iter().sum::<u32>() as f32 * 80.0;
            self.argent += recette - couts;
            self.total += self.visiteurs as i64;
        }
        for k in 0..6 {
            if appui(e, 460.0, 20.0 + k as f32 * 38.0, 170.0, 34.0) && self.argent >= ATTRACTIONS[k].2 {
                self.argent -= ATTRACTIONS[k].2;
                self.construites[k] += 1;
            }
        }
        if appui(e, 460.0, 254.0, 82.0, 30.0) && self.maitres_nageurs > 0 {
            self.maitres_nageurs -= 1;
        }
        if appui(e, 548.0, 254.0, 82.0, 30.0) {
            self.maitres_nageurs += 1;
        }
        if appui(e, 460.0, 292.0, 36.0, 28.0) {
            self.billet = (self.billet - 1.0).max(1.0);
        }
        if appui(e, 594.0, 292.0, 36.0, 28.0) {
            self.billet += 1.0;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(230, 220, 180));
        let mut x = 20.0;
        let mut y = 40.0;
        for k in 0..6 {
            for _ in 0..self.construites[k].min(4) {
                t.rect_rond(x, y, 100.0, 80.0, 20.0, rgb(80, 180, 240));
                t.texte(x + 50.0, y + 36.0, ATTRACTIONS[k].1, 30.0, Color32::WHITE);
                t.texte(x + 50.0, y + 70.0, ATTRACTIONS[k].0, 9.0, Color32::WHITE);
                x += 108.0;
                if x > 340.0 {
                    x = 20.0;
                    y += 90.0;
                }
            }
        }
        for &(bx, by, _) in &self.baigneurs {
            t.rond(bx, by, 4.0, rgb(250, 200, 160));
        }
        for k in 0..self.maitres_nageurs.min(10) {
            t.texte(30.0 + k as f32 * 20.0, 350.0, "🛟", 14.0, Color32::WHITE);
        }
        t.texte_g(10.0, 14.0, &format!("{} · {} · billet {} · jour {}", euros(self.argent), self.meteo.0, euros(self.billet), self.jour), 13.0, gris(30));
        t.texte_g(10.0, 385.0, &self.message, 12.0, gris(30));
        t.rect(450.0, 0.0, 190.0, H, rgb(30, 90, 130));
        for (k, &(n, d, prix, _)) in ATTRACTIONS.iter().enumerate() {
            bouton(t, 460.0, 20.0 + k as f32 * 38.0, 170.0, 34.0, &format!("{d} {n} {:.0}k€", prix / 1000.0), self.argent >= prix);
        }
        bouton(t, 460.0, 254.0, 82.0, 30.0, "− nageur", true);
        bouton(t, 548.0, 254.0, 82.0, 30.0, "+ nageur", true);
        bouton(t, 460.0, 292.0, 36.0, 28.0, "−", true);
        t.texte(545.0, 306.0, "billet", 12.0, Color32::WHITE);
        bouton(t, 594.0, 292.0, 36.0, 28.0, "+", true);
        t.texte(545.0, 340.0, &format!("{} maîtres-nageurs", self.maitres_nageurs), 12.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.total
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Tracteur ----------------

const TW: usize = 32;
const TH: usize = 18;

pub struct Tracteur {
    x: f32,
    y: f32,
    cap: f32,
    champ: Vec<u8>, // 0 herbe, 1 labouré, 2 semé, 3 mûr, 4 récolté
    etape: u8,
    pousse: f32,
    carburant: f32,
    recoltes: i64,
    message: String,
}

impl Tracteur {
    pub fn new() -> Self {
        Tracteur { x: 30.0, y: 200.0, cap: 0.0, champ: vec![0; TW * TH], etape: 1, pousse: 0.0, carburant: 1.0, recoltes: 0, message: "Étape 1 : laboure tout le champ".into() }
    }
    fn fait(&self) -> f32 {
        let but = match self.etape {
            1 => 1,
            2 => 2,
            _ => 4,
        };
        self.champ.iter().filter(|c| **c >= but).count() as f32 / (TW * TH) as f32
    }
}

impl Jeu for Tracteur {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let m = e.solo;
        if m.g {
            self.cap -= dt * 2.0;
        }
        if m.d {
            self.cap += dt * 2.0;
        }
        let v = if m.h { 70.0 } else if m.b { -40.0 } else { 0.0 };
        if v != 0.0 && self.carburant > 0.0 {
            self.x = (self.x + self.cap.cos() * v * dt).clamp(10.0, 630.0);
            self.y = (self.y + self.cap.sin() * v * dt).clamp(40.0, 390.0);
            self.carburant -= dt * 0.006;
        }
        if appui(e, 540.0, 4.0, 90.0, 26.0) {
            self.carburant = 1.0;
            self.recoltes -= 5;
        }
        // l'outil travaille derrière le tracteur
        let (ox, oy) = (self.x - self.cap.cos() * 16.0, self.y - self.cap.sin() * 16.0);
        for k in -2..=2 {
            let (px, py) = (ox - self.cap.sin() * k as f32 * 6.0, oy + self.cap.cos() * k as f32 * 6.0);
            let (cx, cy) = ((px / 20.0) as i32, ((py - 40.0) / 20.0) as i32);
            if cx >= 0 && cy >= 0 && (cx as usize) < TW && (cy as usize) < TH && v > 0.0 {
                let c = &mut self.champ[cy as usize * TW + cx as usize];
                match (self.etape, *c) {
                    (1, 0) => *c = 1,
                    (2, 1) => *c = 2,
                    (4, 3) => {
                        *c = 4;
                    }
                    _ => {}
                }
            }
        }
        match self.etape {
            1 if self.fait() >= 0.95 => {
                self.etape = 2;
                self.message = "Étape 2 : sème le blé partout".into();
            }
            2 if self.fait() >= 0.95 => {
                self.etape = 3;
                self.pousse = 0.0;
                self.message = "Le blé pousse… patience !".into();
            }
            3 => {
                self.pousse += dt / 12.0;
                if self.pousse >= 1.0 {
                    for c in &mut self.champ {
                        if *c == 2 {
                            *c = 3;
                        }
                    }
                    self.etape = 4;
                    self.message = "Étape 3 : le blé est doré, récolte-le !".into();
                }
            }
            4 if self.fait() >= 0.95 => {
                let sacs = self.champ.iter().filter(|c| **c == 4).count() as i64;
                self.recoltes += sacs;
                self.champ = vec![0; TW * TH];
                self.etape = 1;
                self.message = format!("Récolte : {sacs} sacs de blé ! On recommence à labourer");
            }
            _ => {}
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(110, 160, 80));
        for i in 0..TW * TH {
            let (x, y) = ((i % TW) as f32 * 20.0, 40.0 + (i / TW) as f32 * 20.0);
            let c = match self.champ[i] {
                0 => rgb(110, 170, 80),
                1 => rgb(120, 80, 50),
                2 => {
                    let k = if self.etape == 3 { self.pousse } else { 0.0 };
                    Color32::from_rgb((120.0 - k * 40.0) as u8, (80.0 + k * 100.0) as u8, 50)
                }
                3 => rgb(230, 190, 70),
                _ => rgb(200, 180, 120),
            };
            t.rect(x, y, 20.0, 20.0, c);
        }
        let (s, c) = self.cap.sin_cos();
        let corps = [(-14.0, -9.0), (14.0, -9.0), (14.0, 9.0), (-14.0, 9.0)].map(|(a, b): (f32, f32)| (self.x + a * c - b * s, self.y + a * s + b * c));
        t.poly(&corps, rgb(30, 130, 60));
        t.rond(self.x - c * 8.0, self.y - s * 8.0, 7.0, gris(30));
        t.rond(self.x + c * 10.0, self.y + s * 10.0, 4.0, gris(30));
        t.rect(0.0, 0.0, L, 34.0, Color32::from_black_alpha(140));
        t.texte_g(8.0, 17.0, &format!("{} · {:.0} % · {} sacs", self.message, self.fait() * 100.0, self.recoltes), 13.0, Color32::WHITE);
        t.jauge(440.0, 12.0, 90.0, 10.0, self.carburant, rgb(250, 200, 60));
        bouton(t, 540.0, 4.0, 90.0, 26.0, "⛽ Plein", true);
    }
    fn score(&self) -> i64 {
        self.recoltes
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Bibliothèque ----------------

const GENRES_LIVRES: [(&str, Color32); 6] = [
    ("BD", Color32::from_rgb(240, 120, 40)),
    ("Romans", Color32::from_rgb(70, 110, 200)),
    ("Policiers", Color32::from_rgb(60, 60, 70)),
    ("Sciences", Color32::from_rgb(60, 170, 120)),
    ("Histoire", Color32::from_rgb(170, 110, 60)),
    ("Albums", Color32::from_rgb(230, 80, 150)),
];

pub struct Bibliotheque {
    rayons: [u32; 6],
    preteurs: Vec<(usize, f32)>,
    retours: Vec<usize>,
    pretes: Vec<(usize, f32)>,
    choisi: Option<(bool, usize)>,
    budget: f32,
    prets: i64,
    decus: u32,
    prochain: f32,
    message: String,
}

impl Bibliotheque {
    pub fn new() -> Self {
        Bibliotheque { rayons: [4; 6], preteurs: vec![], retours: vec![], pretes: vec![], choisi: None, budget: 100.0, prets: 0, decus: 0, prochain: 1.0, message: "Bonjour ! Les lecteurs arrivent".into() }
    }
}

impl Jeu for Bibliotheque {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.prochain -= dt;
        if self.prochain <= 0.0 && self.preteurs.len() < 5 {
            let genre = if rnd() < 0.35 { 0 } else { de(6) };
            self.preteurs.push((genre, 1.0));
            self.prochain = entre(3.0, 6.0);
        }
        for p in &mut self.preteurs {
            p.1 -= dt / 30.0;
        }
        let avant = self.preteurs.len();
        self.preteurs.retain(|p| p.1 > 0.0);
        self.decus += (avant - self.preteurs.len()) as u32;
        for p in &mut self.pretes {
            p.1 -= dt;
        }
        let mut rendus = vec![];
        self.pretes.retain(|p| {
            if p.1 <= 0.0 {
                rendus.push(p.0);
                false
            } else {
                true
            }
        });
        self.retours.extend(rendus);
        for i in 0..self.preteurs.len() {
            if appui(e, 10.0, 40.0 + i as f32 * 62.0, 130.0, 56.0) {
                self.choisi = Some((true, i));
            }
        }
        for i in 0..self.retours.len().min(8) {
            if appui(e, 520.0, 40.0 + i as f32 * 34.0, 110.0, 30.0) {
                self.choisi = Some((false, i));
            }
        }
        for g in 0..6 {
            if appui(e, 160.0 + (g % 3) as f32 * 118.0, 40.0 + (g / 3) as f32 * 150.0, 110.0, 140.0) {
                match self.choisi {
                    Some((true, i)) if i < self.preteurs.len() => {
                        let voulu = self.preteurs[i].0;
                        if voulu == g && self.rayons[g] > 0 {
                            self.rayons[g] -= 1;
                            self.pretes.push((g, entre(20.0, 40.0)));
                            self.preteurs.remove(i);
                            self.prets += 1;
                            self.budget += 2.0;
                            self.message = "Bonne lecture !".into();
                        } else if voulu != g {
                            self.message = format!("Ce lecteur cherche des {}", GENRES_LIVRES[voulu].0.to_lowercase());
                        } else {
                            self.message = format!("Plus de {} en rayon : achètes-en !", GENRES_LIVRES[g].0.to_lowercase());
                        }
                        self.choisi = None;
                    }
                    Some((false, i)) if i < self.retours.len() => {
                        if self.retours[i] == g {
                            self.retours.remove(i);
                            self.rayons[g] += 1;
                        } else {
                            self.message = "Ce n'est pas le bon rayon".into();
                        }
                        self.choisi = None;
                    }
                    _ => {
                        if self.budget >= 15.0 {
                            self.budget -= 15.0;
                            self.rayons[g] += 1;
                            self.message = format!("Nouveau livre : {}", GENRES_LIVRES[g].0);
                        }
                    }
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(240, 230, 210));
        for (i, &(g, p)) in self.preteurs.iter().enumerate() {
            let y = 40.0 + i as f32 * 62.0;
            t.rect_rond(10.0, y, 130.0, 56.0, 6.0, if self.choisi == Some((true, i)) { rgb(250, 200, 90) } else { Color32::WHITE });
            t.texte_g(16.0, y + 14.0, "Je cherche :", 11.0, gris(60));
            t.texte_g(16.0, y + 32.0, GENRES_LIVRES[g].0, 14.0, GENRES_LIVRES[g].1);
            t.jauge(16.0, y + 46.0, 118.0, 5.0, p, rgb(90, 190, 90));
        }
        for (g, &(n, c)) in GENRES_LIVRES.iter().enumerate() {
            let (x, y) = (160.0 + (g % 3) as f32 * 118.0, 40.0 + (g / 3) as f32 * 150.0);
            t.rect_rond(x, y, 110.0, 140.0, 4.0, rgb(150, 100, 60));
            for k in 0..self.rayons[g].min(18) {
                let (bx, by) = (x + 6.0 + (k % 9) as f32 * 11.0, y + 20.0 + (k / 9) as f32 * 50.0);
                t.rect(bx, by, 9.0, 44.0, c);
            }
            t.texte(x + 55.0, y + 128.0, &format!("{n} ({})", self.rayons[g]), 11.0, Color32::WHITE);
        }
        t.texte(575.0, 20.0, "Livres rendus", 12.0, gris(40));
        for (i, &g) in self.retours.iter().take(8).enumerate() {
            let y = 40.0 + i as f32 * 34.0;
            t.rect_rond(520.0, y, 110.0, 30.0, 4.0, if self.choisi == Some((false, i)) { rgb(250, 200, 90) } else { GENRES_LIVRES[g].1 });
            t.texte(575.0, y + 15.0, GENRES_LIVRES[g].0, 11.0, Color32::WHITE);
        }
        t.texte_g(10.0, 14.0, &format!("{} prêts · {} lecteurs déçus · budget {} (clic sur un rayon = acheter un livre, 15 €)", self.prets, self.decus, euros(self.budget)), 11.0, gris(30));
        t.texte_g(10.0, 385.0, &self.message, 12.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.prets
    }
    fn fini(&self) -> bool {
        self.decus >= 10
    }
}

// ---------------- Élevage de dragons ----------------

const ESPECES: [(&str, Color32, u8, u8); 10] = [
    // nom, couleur, parents (éléments) qui le donnent
    ("Feu", Color32::from_rgb(230, 70, 30), 0, 0),
    ("Glace", Color32::from_rgb(140, 210, 250), 1, 1),
    ("Plante", Color32::from_rgb(70, 180, 60), 2, 2),
    ("Foudre", Color32::from_rgb(250, 220, 40), 3, 3),
    ("Vapeur", Color32::from_rgb(220, 220, 230), 0, 1),
    ("Lave", Color32::from_rgb(150, 40, 20), 0, 2),
    ("Tempête", Color32::from_rgb(90, 90, 170), 1, 3),
    ("Cristal", Color32::from_rgb(200, 150, 250), 1, 2),
    ("Soleil", Color32::from_rgb(250, 160, 40), 0, 3),
    ("Jungle", Color32::from_rgb(40, 120, 90), 2, 3),
];

struct Dragon {
    espece: usize,
    faim: f32,
    age: f32,
}

pub struct Dragons {
    dragons: Vec<Dragon>,
    oeufs: Vec<(usize, f32)>,
    or: f32,
    vus: [bool; 10],
    choix: Vec<usize>,
    message: String,
}

fn element(e: usize) -> Vec<u8> {
    let (_, _, a, b) = ESPECES[e];
    if a == b { vec![a] } else { vec![a, b] }
}

impl Dragons {
    pub fn new() -> Self {
        let mut vus = [false; 10];
        vus[0] = true;
        vus[1] = true;
        Dragons { dragons: vec![Dragon { espece: 0, faim: 0.8, age: 1.0 }, Dragon { espece: 1, faim: 0.8, age: 1.0 }], oeufs: vec![], or: 50.0, vus, choix: vec![], message: "Choisis deux dragons adultes et croise-les !".into() }
    }
}

impl Jeu for Dragons {
    fn maj(&mut self, dt: f32, e: &Entree) {
        for d in &mut self.dragons {
            d.faim = (d.faim - dt * 0.015).max(0.0);
            d.age = (d.age + dt * 0.05).min(1.0);
            if d.faim > 0.2 && d.age >= 1.0 {
                self.or += dt * 0.6;
            }
        }
        for o in &mut self.oeufs {
            o.1 += dt / 20.0;
        }
        let mut nes = vec![];
        self.oeufs.retain(|o| {
            if o.1 >= 1.0 {
                nes.push(o.0);
                false
            } else {
                true
            }
        });
        for n in nes {
            if !self.vus[n] {
                self.message = format!("✨ Nouvelle espèce découverte : dragon {} !", ESPECES[n].0);
            }
            self.vus[n] = true;
            self.dragons.push(Dragon { espece: n, faim: 0.8, age: 0.0 });
        }
        for i in 0..self.dragons.len().min(12) {
            let (x, y) = (10.0 + (i % 4) as f32 * 110.0, 40.0 + (i / 4) as f32 * 110.0);
            if appui(e, x, y, 104.0, 104.0) {
                if let Some(p) = self.choix.iter().position(|&c| c == i) {
                    self.choix.remove(p);
                } else if self.choix.len() < 2 {
                    self.choix.push(i);
                }
            }
        }
        if appui(e, 460.0, 260.0, 170.0, 34.0) && self.or >= 5.0 * self.dragons.len() as f32 {
            self.or -= 5.0 * self.dragons.len() as f32;
            for d in &mut self.dragons {
                d.faim = 1.0;
            }
        }
        if appui(e, 460.0, 300.0, 170.0, 34.0) && self.choix.len() == 2 && self.or >= 40.0 {
            let (a, b) = (&self.dragons[self.choix[0]], &self.dragons[self.choix[1]]);
            if a.age < 1.0 || b.age < 1.0 {
                self.message = "Il faut deux dragons adultes".into();
            } else {
                let (ea, eb) = (element(a.espece), element(b.espece));
                let (x, y) = (ea[de(ea.len())], eb[de(eb.len())]);
                let (x, y) = (x.min(y), x.max(y));
                let enfant = ESPECES.iter().position(|s| s.2 == x && s.3 == y).unwrap_or(0);
                self.oeufs.push((enfant, 0.0));
                self.or -= 40.0;
                self.message = "Un œuf ! Il éclora bientôt…".into();
                self.choix.clear();
            }
        }
        if appui(e, 460.0, 340.0, 170.0, 34.0) && self.choix.len() == 1 && self.dragons.len() > 2 {
            let d = self.dragons.remove(self.choix[0]);
            self.or += 60.0;
            self.message = format!("Dragon {} vendu 60 pièces", ESPECES[d.espece].0);
            self.choix.clear();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 50, 80));
        for (i, d) in self.dragons.iter().enumerate().take(12) {
            let (x, y) = (10.0 + (i % 4) as f32 * 110.0, 40.0 + (i / 4) as f32 * 110.0);
            t.rect_rond(x, y, 104.0, 104.0, 8.0, if self.choix.contains(&i) { rgb(250, 200, 90) } else { Color32::from_white_alpha(25) });
            let c = ESPECES[d.espece].1;
            let k = 0.5 + d.age * 0.5;
            let (cx, cy) = (x + 52.0, y + 50.0);
            t.poly(&[(cx - 30.0 * k, cy), (cx - 6.0, cy - 30.0 * k), (cx, cy)], c);
            t.poly(&[(cx + 30.0 * k, cy), (cx + 6.0, cy - 30.0 * k), (cx, cy)], c);
            t.rond(cx, cy + 6.0, 16.0 * k, c);
            t.rond(cx + 14.0 * k, cy - 8.0 * k, 9.0 * k, c);
            t.rond(cx + 17.0 * k, cy - 10.0 * k, 2.0, gris(20));
            t.texte(x + 52.0, y + 84.0, ESPECES[d.espece].0, 11.0, Color32::WHITE);
            t.jauge(x + 10.0, y + 94.0, 84.0, 5.0, d.faim, rgb(230, 120, 60));
        }
        for (k, &(n, p)) in self.oeufs.iter().enumerate() {
            let x = 470.0 + k as f32 * 30.0;
            t.rond(x, 30.0, 12.0, if p > 0.8 { ESPECES[n].1 } else { rgb(240, 230, 210) });
            t.jauge(x - 12.0, 46.0, 24.0, 4.0, p, rgb(250, 200, 80));
        }
        t.texte_g(460.0, 70.0, "Espèces découvertes :", 12.0, Color32::WHITE);
        for (k, &(n, c, ..)) in ESPECES.iter().enumerate() {
            let (x, y) = (460.0 + (k % 2) as f32 * 85.0, 90.0 + (k / 2) as f32 * 30.0);
            t.rond(x + 8.0, y + 8.0, 7.0, if self.vus[k] { c } else { gris(70) });
            t.texte_g(x + 20.0, y + 8.0, if self.vus[k] { n } else { "?" }, 11.0, Color32::WHITE);
        }
        bouton(t, 460.0, 260.0, 170.0, 34.0, &format!("🍖 Nourrir tout ({:.0} or)", 5.0 * self.dragons.len() as f32), self.or >= 5.0 * self.dragons.len() as f32);
        bouton(t, 460.0, 300.0, 170.0, 34.0, "💞 Croiser (40 or)", self.choix.len() == 2 && self.or >= 40.0);
        bouton(t, 460.0, 340.0, 170.0, 34.0, "Vendre (60 or)", self.choix.len() == 1);
        t.texte_g(10.0, 14.0, &format!("🪙 {:.0} or · {}", self.or, self.message), 12.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.vus.iter().filter(|v| **v).count() as i64
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Festival de musique ----------------

const GROUPES: [(&str, &str, f32, f32); 12] = [
    ("Les Volcans", "Rock", 3000.0, 0.5), ("DJ Pastèque", "Électro", 5000.0, 0.65), ("Lune Rousse", "Pop", 9000.0, 0.85), ("Les Hiboux", "Folk", 1500.0, 0.35),
    ("Métal Hurlant", "Métal", 4000.0, 0.55), ("Brass Banda", "Fanfare", 1200.0, 0.3), ("MC Galet", "Rap", 7000.0, 0.75), ("Les Sœurs Soleil", "Pop", 15000.0, 0.95),
    ("Orchestre du Lac", "Classique", 6000.0, 0.45), ("Reggae Coco", "Reggae", 3500.0, 0.5), ("Les Rois du Twist", "Rock", 2500.0, 0.4), ("Bulle Funk", "Funk", 4500.0, 0.6),
];

pub struct Festival {
    creneaux: [Option<usize>; 6],
    choisi: Option<usize>,
    billet: f32,
    services: u32,
    argent: f32,
    edition: u32,
    resultat: Option<(u32, f32, f32)>,
    anim: f32,
    meilleur: i64,
}

impl Festival {
    pub fn new() -> Self {
        Festival { creneaux: [None; 6], choisi: None, billet: 40.0, services: 2, argent: 30000.0, edition: 1, resultat: None, anim: 0.0, meilleur: 0 }
    }
}

impl Jeu for Festival {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.anim += dt;
        if self.resultat.is_some() {
            if appui(e, 240.0, 330.0, 160.0, 40.0) {
                self.resultat = None;
                self.creneaux = [None; 6];
                self.edition += 1;
            }
            return;
        }
        for g in 0..12 {
            if appui(e, 10.0 + (g % 2) as f32 * 150.0, 30.0 + (g / 2) as f32 * 46.0, 146.0, 42.0) {
                self.choisi = Some(g);
            }
        }
        for c in 0..6 {
            if appui(e, 320.0 + (c % 2) as f32 * 155.0, 30.0 + (c / 2) as f32 * 60.0, 150.0, 54.0) {
                if let Some(g) = self.choisi {
                    if !self.creneaux.contains(&Some(g)) {
                        self.creneaux[c] = Some(g);
                    }
                    self.choisi = None;
                } else {
                    self.creneaux[c] = None;
                }
            }
        }
        if appui(e, 320.0, 220.0, 36.0, 28.0) {
            self.billet = (self.billet - 5.0).max(5.0);
        }
        if appui(e, 434.0, 220.0, 36.0, 28.0) {
            self.billet += 5.0;
        }
        if appui(e, 475.0, 220.0, 36.0, 28.0) && self.services > 0 {
            self.services -= 1;
        }
        if appui(e, 594.0, 220.0, 36.0, 28.0) && self.services < 5 {
            self.services += 1;
        }
        if appui(e, 400.0, 330.0, 230.0, 44.0) && self.creneaux.iter().any(|c| c.is_some()) {
            let groupes: Vec<usize> = self.creneaux.iter().flatten().copied().collect();
            let cachets: f32 = groupes.iter().map(|&g| GROUPES[g].2).sum();
            let affiche: f32 = groupes.iter().map(|&g| GROUPES[g].3).sum::<f32>();
            let styles: std::collections::HashSet<&str> = groupes.iter().map(|&g| GROUPES[g].1).collect();
            let variete = 1.0 + styles.len() as f32 * 0.05;
            let meteo = entre(0.7, 1.1);
            let public = (affiche * 2500.0 * variete * meteo * (50.0 / self.billet).clamp(0.2, 1.6)) as u32;
            let capacite = 2000 + self.services * 2500;
            let public = public.min(capacite);
            let satisfaction = (0.5 + self.services as f32 * 0.1 + if public as f32 > capacite as f32 * 0.9 { -0.2 } else { 0.0 }).clamp(0.0, 1.0);
            let gain = public as f32 * (self.billet + 8.0 * satisfaction) - cachets - self.services as f32 * 3000.0;
            self.argent += gain;
            self.meilleur = self.meilleur.max(public as i64);
            self.resultat = Some((public, gain, satisfaction));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 20, 60));
        if let Some((public, gain, sat)) = self.resultat {
            t.rect(170.0, 120.0, 300.0, 120.0, rgb(30, 30, 40));
            t.poly(&[(160.0, 120.0), (480.0, 120.0), (320.0, 60.0)], rgb(200, 60, 90));
            for k in 0..8 {
                let a = self.anim * 2.0 + k as f32;
                t.trait_(320.0, 70.0, 320.0 + a.cos() * 300.0, 300.0, 6.0, Color32::from_rgba_unmultiplied(250, 220, 100, 40));
            }
            for k in 0..((public / 200).min(150)) {
                let x = 20.0 + (k as f32 * 37.0) % 600.0;
                let y = 260.0 + (k as f32 * 13.0) % 60.0 + (self.anim * 8.0 + k as f32).sin() * 3.0;
                t.rond(x, y, 4.0, [rgb(250, 200, 160), rgb(200, 150, 110), rgb(140, 100, 70)][k as usize % 3]);
            }
            t.texte(320.0, 30.0, &format!("Édition {} : {} festivaliers, satisfaction {:.0} %", self.edition, public, sat * 100.0), 15.0, Color32::WHITE);
            t.texte(320.0, 50.0, &format!("Résultat : {}", euros(gain)), 14.0, if gain >= 0.0 { rgb(140, 240, 140) } else { rgb(255, 140, 130) });
            bouton(t, 240.0, 330.0, 160.0, 40.0, "Édition suivante", true);
            return;
        }
        t.texte_g(10.0, 14.0, "Groupes (clique puis un créneau)", 12.0, Color32::WHITE);
        for (g, &(n, s, prix, pop)) in GROUPES.iter().enumerate() {
            let (x, y) = (10.0 + (g % 2) as f32 * 150.0, 30.0 + (g / 2) as f32 * 46.0);
            let pris = self.creneaux.contains(&Some(g));
            t.rect_rond(x, y, 146.0, 42.0, 5.0, if self.choisi == Some(g) { rgb(240, 170, 60) } else if pris { gris(80) } else { rgb(90, 60, 120) });
            t.texte_g(x + 5.0, y + 12.0, n, 11.0, Color32::WHITE);
            t.texte_g(x + 5.0, y + 28.0, &format!("{s} · {}", euros(prix)), 10.0, rgb(255, 230, 150));
            t.jauge(x + 100.0, y + 24.0, 40.0, 6.0, pop, rgb(250, 120, 180));
        }
        for c in 0..6 {
            let (x, y) = (320.0 + (c % 2) as f32 * 155.0, 30.0 + (c / 2) as f32 * 60.0);
            t.rect_rond(x, y, 150.0, 54.0, 6.0, rgb(60, 40, 90));
            t.texte_g(x + 6.0, y + 12.0, &format!("Jour {} · scène {}", c / 2 + 1, c % 2 + 1), 10.0, gris(200));
            if let Some(g) = self.creneaux[c] {
                t.texte_g(x + 6.0, y + 34.0, GROUPES[g].0, 13.0, Color32::WHITE);
            }
        }
        bouton(t, 320.0, 220.0, 36.0, 28.0, "−", true);
        t.texte(395.0, 234.0, &format!("billet {}", euros(self.billet)), 11.0, Color32::WHITE);
        bouton(t, 434.0, 220.0, 36.0, 28.0, "+", true);
        bouton(t, 475.0, 220.0, 36.0, 28.0, "−", true);
        t.texte(553.0, 234.0, &format!("{} services", self.services), 11.0, Color32::WHITE);
        bouton(t, 594.0, 220.0, 36.0, 28.0, "+", true);
        t.texte_g(320.0, 270.0, "Services : toilettes, buvettes, secours (3000 € chacun).", 10.0, gris(200));
        t.texte_g(320.0, 290.0, &format!("Budget : {} · record {} festivaliers", euros(self.argent), self.meilleur), 12.0, rgb(255, 230, 150));
        bouton(t, 400.0, 330.0, 230.0, 44.0, "🎉 Lancer le festival !", self.creneaux.iter().any(|c| c.is_some()));
    }
    fn score(&self) -> i64 {
        self.meilleur
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Traversée de l'Atlantique ----------------

pub struct Voilier {
    lon: f32,
    lat: f32,
    cap: f32,
    voile: f32,
    vent: (f32, f32),
    jours: f32,
    vivres: f32,
    degats: f32,
    tempetes: Vec<(f32, f32, f32)>,
    sillage: Vec<(f32, f32)>,
    fin: Option<bool>,
}

fn carte_atl(lon: f32, lat: f32) -> (f32, f32) {
    (20.0 + (lon + 65.0) * 9.2, 380.0 - (lat - 10.0) * 9.0)
}

impl Voilier {
    pub fn new() -> Self {
        Voilier { lon: -1.15, lat: 46.15, cap: 3.6, voile: 1.0, vent: (3.4, 15.0), jours: 0.0, vivres: 40.0, degats: 0.0, tempetes: vec![], sillage: vec![], fin: None }
    }
}

impl Jeu for Voilier {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.fin.is_some() {
            return;
        }
        let m = e.solo;
        if m.g {
            self.cap -= dt * 0.8;
        }
        if m.d {
            self.cap += dt * 0.8;
        }
        if m.appui[2] {
            self.voile = (self.voile + 0.25).min(1.0);
        }
        if m.appui[3] {
            self.voile = (self.voile - 0.25).max(0.25);
        }
        let jours = dt * 0.4;
        self.jours += jours;
        self.vivres -= jours;
        // le vent tourne doucement ; les alizés soufflent de l'est plus au sud
        let alize = ((40.0 - self.lat) / 20.0).clamp(0.0, 1.0);
        let dir_vent = (self.vent.0 + (rnd() - 0.5) * dt * 0.3) * (1.0 - alize * 0.02) + 3.3 * alize * 0.02;
        self.vent.0 = dir_vent;
        self.vent.1 = (self.vent.1 + (rnd() - 0.5) * dt * 4.0).clamp(5.0, 30.0);
        // vitesse selon l'angle au vent (rien face au vent)
        let angle = ((self.cap - (self.vent.0 + std::f32::consts::PI)).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
        let rendement = if angle < 0.7 { 0.0 } else { (angle - 0.7).sin().max(0.3) };
        let mut vitesse = self.vent.1 * 0.5 * rendement * self.voile;
        if rnd() < dt * 0.06 && self.tempetes.len() < 3 {
            self.tempetes.push((entre(-55.0, -10.0), entre(15.0, 45.0), entre(2.0, 4.0)));
        }
        for t in &mut self.tempetes {
            t.0 += dt * 0.3;
            if dist((t.0, t.1), (self.lon, self.lat)) < t.2 {
                vitesse *= 1.3;
                if self.voile > 0.5 {
                    self.degats += dt * 0.15;
                }
            }
        }
        self.tempetes.retain(|t| t.0 < 0.0);
        let d = vitesse * jours * 24.0 / 60.0; // en degrés (1 degré ~ 60 milles)
        self.lon += self.cap.cos() * d / self.lat.to_radians().cos().max(0.3);
        self.lat -= self.cap.sin() * d;
        self.lat = self.lat.clamp(10.0, 52.0);
        self.lon = self.lon.clamp(-65.0, 1.0);
        if self.sillage.last().is_none_or(|p| dist(*p, (self.lon, self.lat)) > 0.5) {
            self.sillage.push((self.lon, self.lat));
        }
        if dist((self.lon, self.lat), (-61.5, 16.2)) < 1.2 {
            self.fin = Some(true);
        } else if self.vivres <= 0.0 || self.degats >= 1.0 {
            self.fin = Some(false);
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 90, 160));
        // côtes simplifiées : Europe et Afrique à droite, Antilles à gauche
        let europe = [(-1.0, 52.0), (-5.0, 48.5), (-1.5, 46.0), (-1.8, 43.4), (-9.0, 43.0), (-9.5, 37.0), (-6.0, 36.0), (-10.0, 30.0), (-17.0, 21.0), (-17.5, 14.0), (-16.0, 10.0), (1.0, 10.0), (1.0, 52.0)];
        let pts: Vec<(f32, f32)> = europe.iter().map(|&(a, b)| carte_atl(a, b)).collect();
        let centre = carte_atl(0.0, 30.0);
        for i in 0..pts.len() {
            t.poly(&[centre, pts[i], pts[(i + 1) % pts.len()]], rgb(190, 170, 120));
        }
        for &(lo, la, r) in &[(-61.5f32, 16.2f32, 0.6f32), (-61.0, 14.6, 0.5), (-66.0, 18.2, 1.0), (-72.0, 19.0, 1.4), (-77.0, 21.5, 1.6)] {
            let (x, y) = carte_atl(lo, la);
            t.rond(x, y, r * 9.0, rgb(110, 170, 80));
        }
        let (gx, gy) = carte_atl(-61.5, 16.2);
        t.cercle(gx, gy, 12.0, 2.0, rgb(255, 230, 80));
        t.texte(gx, gy + 20.0, "Guadeloupe", 11.0, Color32::WHITE);
        for &(lo, la, r) in &self.tempetes {
            let (x, y) = carte_atl(lo, la);
            t.rond(x, y, r * 9.0, Color32::from_rgba_unmultiplied(60, 60, 70, 140));
            t.texte(x, y, "🌀", 18.0, Color32::WHITE);
        }
        let s: Vec<(f32, f32)> = self.sillage.iter().map(|&(a, b)| carte_atl(a, b)).collect();
        if s.len() > 1 {
            t.ligne(&s, 1.5, Color32::from_white_alpha(150));
        }
        let (bx, by) = carte_atl(self.lon, self.lat);
        let (c, sn) = (self.cap.cos(), self.cap.sin());
        t.poly(&[(bx + c * 9.0, by + sn * 9.0), (bx - c * 6.0 - sn * 4.0, by - sn * 6.0 + c * 4.0), (bx - c * 6.0 + sn * 4.0, by - sn * 6.0 - c * 4.0)], Color32::WHITE);
        // girouette
        let (vx, vy) = (400.0, 330.0);
        t.rond(vx, vy, 30.0, Color32::from_black_alpha(80));
        let a = self.vent.0;
        t.trait_(vx + a.cos() * 26.0, vy + a.sin() * 26.0, vx - a.cos() * 26.0, vy - a.sin() * 26.0, 3.0, rgb(255, 230, 120));
        t.rond(vx - a.cos() * 26.0, vy - a.sin() * 26.0, 4.0, rgb(255, 230, 120));
        t.texte(vx, vy + 42.0, &format!("vent {:.0} nœuds", self.vent.1), 11.0, Color32::WHITE);
        t.rect(0.0, 0.0, L, 26.0, Color32::from_black_alpha(120));
        t.texte_g(8.0, 13.0, &format!("Jour {:.0} · vivres {:.0} j · voile {:.0} % · coque {:.0} %", self.jours, self.vivres, self.voile * 100.0, (1.0 - self.degats) * 100.0), 13.0, Color32::WHITE);
        if let Some(g) = self.fin {
            bravo(t, &if g { format!("Terre ! Arrivé en Guadeloupe en {:.0} jours (R pour rejouer)", self.jours) } else { "Le bateau a dû abandonner… (R pour rejouer)".to_string() });
        }
    }
    fn score(&self) -> i64 {
        if self.fin == Some(true) { (100.0 - self.jours).max(1.0) as i64 } else { 0 }
    }
    fn fini(&self) -> bool {
        self.fin.is_some()
    }
}

// ---------------- Écurie de Formule 1 ----------------

const PILOTES_F1: [&str; 10] = ["Toi n°1", "Toi n°2", "Vitesse", "Rapido", "Tonnerre", "Fusée", "Bolide", "Turbo", "Éclair", "Comète"];
const PNEUS: [(&str, f32, f32); 3] = [("Tendres", 1.5, 0.035), ("Mediums", 1.0, 0.02), ("Durs", 0.6, 0.012)]; // gain, usure par tour

pub struct F1 {
    parties: [f32; 3],
    budget: f32,
    pneus: usize,
    arret: u32,
    course: Option<(Vec<(usize, f32, f32, bool)>, u32, f32)>,
    gp: u32,
    points: [i64; 10],
    forces: [f32; 10],
    message: String,
}

impl F1 {
    pub fn new() -> Self {
        let mut forces = [0.0; 10];
        for (k, f) in forces.iter_mut().enumerate().skip(2) {
            *f = 50.0 + k as f32 * 1.5 + entre(-3.0, 3.0);
        }
        F1 { parties: [50.0; 3], budget: 1_000_000.0, pneus: 1, arret: 12, course: None, gp: 1, points: [0; 10], forces, message: "Prépare la voiture puis lance le Grand Prix".into() }
    }
    fn force(&self) -> f32 {
        self.parties.iter().sum::<f32>() / 3.0
    }
}

const BAREME: [i64; 10] = [25, 18, 15, 12, 10, 8, 6, 4, 2, 1];

impl Jeu for F1 {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let (ma_force, mes_pneus, mon_arret, forces) = (self.force(), self.pneus, self.arret, self.forces);
        if let Some((ref mut voitures, ref mut tour, ref mut t)) = self.course {
            *t += dt;
            if *tour < 25 && *t > 0.3 {
                *t = 0.0;
                *tour += 1;
                for v in voitures.iter_mut() {
                    let (force, pneu) = if v.0 < 2 { (ma_force, mes_pneus) } else { (forces[v.0], v.0 % 3) };
                    let usure = PNEUS[pneu].2 * *tour as f32;
                    let mut temps = 90.0 - force * 0.08 - PNEUS[pneu].1 * 0.3 + usure * 20.0 + entre(0.0, 0.6);
                    let arret = if v.0 < 2 { mon_arret } else { 10 + v.0 as u32 };
                    if *tour == arret && !v.3 {
                        temps += 22.0;
                        v.3 = true;
                    }
                    if v.3 {
                        temps -= usure * 20.0 * 0.8;
                    }
                    v.1 += temps;
                }
                voitures.sort_by(|a, b| a.1.total_cmp(&b.1));
                if *tour == 25 {
                    for (rang, v) in voitures.iter().enumerate() {
                        self.points[v.0] += BAREME[rang];
                    }
                    let r: Vec<usize> = voitures.iter().enumerate().filter(|(_, v)| v.0 < 2).map(|(r, _)| r + 1).collect();
                    self.message = format!("GP {} terminé : tes pilotes finissent {}e et {}e", self.gp, r[0], r[1]);
                    self.budget += 300_000.0 + (12 - r[0].min(11)) as f32 * 50_000.0;
                }
            }
            if *tour >= 25 && e.clic {
                self.course = None;
                self.gp += 1;
                for f in self.forces.iter_mut().skip(2) {
                    *f += entre(0.0, 1.5);
                }
            }
            return;
        }
        for k in 0..3 {
            if appui(e, 20.0, 60.0 + k as f32 * 50.0, 200.0, 40.0) && self.budget >= 200_000.0 {
                self.budget -= 200_000.0;
                self.parties[k] += entre(1.0, 4.0);
            }
        }
        for k in 0..3 {
            if appui(e, 260.0 + k as f32 * 76.0, 60.0, 72.0, 40.0) {
                self.pneus = k;
            }
        }
        if appui(e, 260.0, 130.0, 40.0, 30.0) && self.arret > 3 {
            self.arret -= 1;
        }
        if appui(e, 434.0, 130.0, 40.0, 30.0) && self.arret < 22 {
            self.arret += 1;
        }
        if appui(e, 260.0, 320.0, 214.0, 50.0) {
            let voitures = (0..10).map(|k| (k, k as f32 * 0.4, 0.0, false)).collect();
            self.course = Some((voitures, 0, 0.0));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 35));
        if let Some((ref voitures, tour, _)) = self.course {
            t.texte(320.0, 20.0, &format!("Grand Prix n°{} · tour {}/25", self.gp, tour), 16.0, Color32::WHITE);
            let premier = voitures[0].1;
            for (r, v) in voitures.iter().enumerate() {
                let y = 50.0 + r as f32 * 32.0;
                let moi = v.0 < 2;
                t.rect_rond(40.0, y, 560.0, 28.0, 5.0, if moi { rgb(200, 40, 40) } else { gris(60) });
                t.texte_g(50.0, y + 14.0, &format!("{}. {}", r + 1, PILOTES_F1[v.0]), 13.0, Color32::WHITE);
                t.texte_g(300.0, y + 14.0, &if r == 0 { "en tête".to_string() } else { format!("+{:.1} s", v.1 - premier) }, 12.0, gris(220));
                if v.3 {
                    t.texte_g(450.0, y + 14.0, "🔧 arrêt fait", 11.0, gris(200));
                }
            }
            if tour >= 25 {
                bravo(t, &format!("{} · clique pour continuer", self.message));
            }
            return;
        }
        t.texte_g(20.0, 20.0, &format!("Grand Prix n°{} · budget {}", self.gp, euros(self.budget)), 15.0, Color32::WHITE);
        for (k, n) in ["Moteur", "Aérodynamique", "Châssis"].iter().enumerate() {
            bouton(t, 20.0, 60.0 + k as f32 * 50.0, 200.0, 40.0, &format!("{n} {:.0} (+ 200 k€)", self.parties[k]), self.budget >= 200_000.0);
        }
        for (k, &(n, ..)) in PNEUS.iter().enumerate() {
            bouton(t, 260.0 + k as f32 * 76.0, 60.0, 72.0, 40.0, n, self.pneus == k);
        }
        bouton(t, 260.0, 130.0, 40.0, 30.0, "−", true);
        t.texte(367.0, 145.0, &format!("arrêt au tour {}", self.arret), 13.0, Color32::WHITE);
        bouton(t, 434.0, 130.0, 40.0, 30.0, "+", true);
        t.texte_g(260.0, 190.0, "Tendres : rapides mais s'usent vite.", 11.0, gris(200));
        t.texte_g(260.0, 206.0, "Durs : plus lents mais tiennent longtemps.", 11.0, gris(200));
        bouton(t, 260.0, 320.0, 214.0, 50.0, "🏁 Lancer le Grand Prix", true);
        let mut cl: Vec<usize> = (0..10).collect();
        cl.sort_by_key(|&k| std::cmp::Reverse(self.points[k]));
        t.texte_g(510.0, 20.0, "Championnat", 13.0, Color32::WHITE);
        for (r, &k) in cl.iter().enumerate() {
            t.texte_g(510.0, 44.0 + r as f32 * 20.0, &format!("{}. {} {}", r + 1, PILOTES_F1[k], self.points[k]), 11.0, if k < 2 { rgb(255, 140, 130) } else { gris(210) });
        }
        t.texte_g(20.0, 385.0, &self.message, 12.0, rgb(255, 230, 150));
    }
    fn score(&self) -> i64 {
        self.points[0] + self.points[1]
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Métro ----------------

const STATIONS_METRO: [&str; 8] = ["Gare", "Opéra", "Marché", "Parc", "Hôpital", "Université", "Stade", "Plage"];

struct Rame {
    pos: f32,
    sens: f32,
    arret: f32,
    retenue: bool,
    passagers: u32,
}

pub struct Metro {
    rames: Vec<Rame>,
    quais: [f32; 8],
    transportes: i64,
    plaintes: u32,
    temps: f32,
    message: String,
}

impl Metro {
    pub fn new() -> Self {
        Metro { rames: vec![Rame { pos: 0.0, sens: 1.0, arret: 0.0, retenue: false, passagers: 0 }, Rame { pos: 7.0, sens: -1.0, arret: 0.0, retenue: false, passagers: 0 }], quais: [0.0; 8], transportes: 0, plaintes: 0, temps: 8.0 * 60.0, message: "Heure de pointe à 8h30 et 18h !".into() }
    }
    fn x(pos: f32) -> f32 {
        50.0 + pos * 77.0
    }
}

impl Jeu for Metro {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt * 2.0;
        let h = (self.temps / 60.0) % 24.0;
        let pointe = 1.0 + 3.0 * (-((h - 8.5) / 1.0).powi(2)).exp() + 3.0 * (-((h - 18.0) / 1.2).powi(2)).exp();
        for q in &mut self.quais {
            *q += dt * pointe * entre(0.5, 1.5);
            if *q > 120.0 && rnd() < dt * 0.5 {
                self.plaintes += 1;
                *q -= 30.0;
            }
        }
        let positions: Vec<(f32, f32)> = self.rames.iter().map(|r| (r.pos, r.sens)).collect();
        for (i, r) in self.rames.iter_mut().enumerate() {
            if r.arret > 0.0 {
                r.arret -= dt;
                continue;
            }
            if r.retenue {
                continue;
            }
            // distance de sécurité avec la rame devant dans le même sens
            let devant = positions.iter().enumerate().any(|(j, &(p, s))| j != i && s == r.sens && (p - r.pos) * r.sens > 0.0 && (p - r.pos).abs() < 0.6);
            if devant {
                continue;
            }
            let avant = r.pos;
            r.pos += r.sens * dt * 0.5;
            let station = if r.sens > 0.0 { avant.floor() + 1.0 } else { avant.ceil() - 1.0 };
            if (r.sens > 0.0 && r.pos >= station) || (r.sens < 0.0 && r.pos <= station) {
                r.pos = station;
                let s = station as usize;
                let descendent = (r.passagers as f32 * entre(0.2, 0.5)) as u32;
                r.passagers -= descendent;
                self.transportes += descendent as i64;
                let montent = (self.quais[s] as u32).min(150 - r.passagers);
                r.passagers += montent;
                self.quais[s] -= montent as f32;
                r.arret = 1.0;
                if s == 0 || s == 7 {
                    r.sens = -r.sens;
                    self.transportes += r.passagers as i64;
                    r.passagers = 0;
                }
            }
        }
        if appui(e, 20.0, 350.0, 150.0, 36.0) && self.rames.len() < 8 {
            self.rames.push(Rame { pos: 0.0, sens: 1.0, arret: 1.0, retenue: false, passagers: 0 });
        }
        if appui(e, 180.0, 350.0, 150.0, 36.0) && self.rames.len() > 1 {
            self.rames.pop();
        }
        if e.clic {
            if let Some(s) = e.souris {
                for r in &mut self.rames {
                    let y = if r.sens > 0.0 { 160.0 } else { 220.0 };
                    if dist((s.x, s.y), (Self::x(r.pos), y)) < 24.0 {
                        r.retenue = !r.retenue;
                    }
                }
            }
        }
        self.message = format!("{:02}h{:02} · {}", h as u32, ((h.fract()) * 60.0) as u32, if pointe > 2.0 { "heure de pointe !" } else { "trafic calme" });
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 40));
        t.rect(40.0, 158.0, 560.0, 4.0, gris(120));
        t.rect(40.0, 218.0, 560.0, 4.0, gris(120));
        for (k, n) in STATIONS_METRO.iter().enumerate() {
            let x = Self::x(k as f32);
            t.rect(x - 16.0, 140.0, 32.0, 100.0, Color32::from_white_alpha(25));
            t.texte(x, 125.0, n, 11.0, Color32::WHITE);
            let q = self.quais[k];
            let c = if q > 100.0 { rgb(240, 70, 60) } else if q > 50.0 { rgb(240, 180, 60) } else { rgb(120, 200, 120) };
            t.rect(x - 10.0, 110.0 - (q * 0.6).min(80.0), 20.0, (q * 0.6).min(80.0), c);
            t.texte(x, 255.0, &format!("{:.0}", q), 10.0, gris(200));
        }
        for r in &self.rames {
            let y = if r.sens > 0.0 { 160.0 } else { 220.0 };
            let x = Self::x(r.pos);
            t.rect_rond(x - 22.0, y - 10.0, 44.0, 20.0, 6.0, if r.retenue { rgb(240, 160, 40) } else { rgb(60, 140, 230) });
            t.texte(x, y, &r.passagers.to_string(), 10.0, Color32::WHITE);
        }
        t.texte_g(20.0, 20.0, &format!("{} · {} voyageurs · {} plaintes", self.message, self.transportes, self.plaintes), 14.0, Color32::WHITE);
        t.texte_g(20.0, 300.0, "Clique une rame pour la retenir (orange) ou la relâcher.", 12.0, gris(200));
        bouton(t, 20.0, 350.0, 150.0, 36.0, &format!("+ Rame ({})", self.rames.len()), self.rames.len() < 8);
        bouton(t, 180.0, 350.0, 150.0, 36.0, "− Rame", self.rames.len() > 1);
    }
    fn score(&self) -> i64 {
        self.transportes - self.plaintes as i64 * 20
    }
    fn fini(&self) -> bool {
        self.plaintes >= 30
    }
}

// ---------------- Boutique de vêtements ----------------

const HABITS: [(&str, &str, f32, f32, [f32; 4]); 8] = [
    // nom, dessin, coût, prix, envie selon la saison (printemps, été, automne, hiver)
    ("T-shirt", "👕", 4.0, 15.0, [1.0, 2.0, 0.6, 0.2]),
    ("Short", "🩳", 5.0, 18.0, [0.6, 2.0, 0.3, 0.1]),
    ("Robe", "👗", 12.0, 40.0, [1.2, 1.6, 0.6, 0.3]),
    ("Jean", "👖", 15.0, 45.0, [1.0, 0.8, 1.2, 1.0]),
    ("Pull", "🧶", 12.0, 35.0, [0.6, 0.1, 1.4, 1.8]),
    ("Manteau", "🧥", 30.0, 90.0, [0.2, 0.0, 1.0, 2.0]),
    ("Écharpe", "🧣", 4.0, 15.0, [0.2, 0.0, 1.0, 2.0]),
    ("Baskets", "👟", 20.0, 60.0, [1.2, 1.2, 1.0, 0.8]),
];

pub struct Vetements {
    stock: [u32; 8],
    vitrine: usize,
    soldes: bool,
    semaine: u32,
    argent: f32,
    minuterie: f32,
    message: String,
    vendus: i64,
}

impl Vetements {
    pub fn new() -> Self {
        Vetements { stock: [10; 8], vitrine: 0, soldes: false, semaine: 10, argent: 2000.0, minuterie: 5.0, message: "Le printemps arrive !".into(), vendus: 0 }
    }
    fn saison(&self) -> usize {
        (((self.semaine % 52) + 3) / 13 % 4) as usize
    }
}

impl Jeu for Vetements {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.minuterie -= dt;
        if self.minuterie <= 0.0 {
            self.minuterie = 5.0;
            self.semaine += 1;
            let s = self.saison();
            let mut recette = 0.0;
            for k in 0..8 {
                let mut envie = HABITS[k].4[s] * entre(4.0, 9.0);
                if k == self.vitrine {
                    envie *= 1.6;
                }
                if self.soldes {
                    envie *= 1.8;
                }
                let v = (envie as u32).min(self.stock[k]);
                self.stock[k] -= v;
                self.vendus += v as i64;
                recette += v as f32 * HABITS[k].3 * if self.soldes { 0.6 } else { 1.0 };
            }
            let loyer = 250.0 + self.stock.iter().sum::<u32>() as f32 * 0.5;
            self.argent += recette - loyer;
            self.message = format!("Semaine {} ({}) : +{} de ventes, -{} de loyer et stockage", self.semaine % 52, ["printemps", "été", "automne", "hiver"][s], euros(recette), euros(loyer));
        }
        for k in 0..8 {
            let y = 40.0 + k as f32 * 40.0;
            if appui(e, 380.0, y, 80.0, 34.0) && self.argent >= HABITS[k].2 * 10.0 {
                self.argent -= HABITS[k].2 * 10.0;
                self.stock[k] += 10;
            }
            if appui(e, 466.0, y, 80.0, 34.0) {
                self.vitrine = k;
            }
        }
        if appui(e, 556.0, 40.0, 76.0, 70.0) {
            self.soldes = !self.soldes;
        }
    }
    fn dessiner(&self, t: &Toile) {
        let s = self.saison();
        t.fond([rgb(220, 240, 210), rgb(250, 235, 190), rgb(240, 210, 180), rgb(215, 225, 240)][s]);
        t.texte_g(10.0, 16.0, &format!("{} · {} · {} vendus", ["🌸 Printemps", "☀ Été", "🍂 Automne", "❄ Hiver"][s], euros(self.argent), self.vendus), 14.0, gris(30));
        for (k, &(n, d, cout, prix, envie)) in HABITS.iter().enumerate() {
            let y = 40.0 + k as f32 * 40.0;
            t.rect_rond(10.0, y, 360.0, 34.0, 5.0, if k == self.vitrine { rgb(255, 230, 150) } else { Color32::from_white_alpha(140) });
            t.texte_g(16.0, y + 17.0, &format!("{d} {n}"), 13.0, gris(30));
            t.texte_g(130.0, y + 17.0, &format!("stock {}", self.stock[k]), 12.0, gris(50));
            t.texte_g(210.0, y + 17.0, &format!("{} → {}", euros(cout), euros(prix)), 11.0, gris(60));
            t.jauge(310.0, y + 13.0, 54.0, 8.0, envie[s] / 2.0, rgb(240, 120, 150));
            bouton(t, 380.0, y, 80.0, 34.0, &format!("+10 ({:.0}€)", cout * 10.0), self.argent >= cout * 10.0);
            bouton(t, 466.0, y, 80.0, 34.0, "Vitrine", k == self.vitrine);
        }
        t.rect_rond(556.0, 40.0, 76.0, 70.0, 8.0, if self.soldes { rgb(230, 50, 60) } else { gris(150) });
        t.texte(594.0, 66.0, "SOLDES", 14.0, Color32::WHITE);
        t.texte(594.0, 88.0, if self.soldes { "-40 %" } else { "non" }, 12.0, Color32::WHITE);
        t.texte_g(10.0, 385.0, &self.message, 11.0, gris(30));
    }
    fn score(&self) -> i64 {
        self.vendus
    }
    fn fini(&self) -> bool {
        self.argent < -2000.0
    }
}
