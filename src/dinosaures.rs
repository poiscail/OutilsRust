//! Dinosaures : une encyclopédie illustrée. Les fiches (époque, taille, poids, régime, lieu) sont dans
//! Outils ; la photo et le texte de présentation viennent de Wikipédia (gardés une fois chargés).
//! Comparaison de taille avec toi (et un bus), frise du temps du Trias au Crétacé, petit quiz.
use crate::outil::{charger, enregistrer, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Forme {
    /// sur deux pattes (T. rex, raptors)
    Bipede,
    /// grand herbivore au long cou (diplodocus)
    Sauropode,
    /// sur quatre pattes (tricératops, stégosaure)
    Quadrupede,
    /// reptile volant (pas un dinosaure)
    Volant,
    /// reptile marin (pas un dinosaure)
    Marin,
    /// dinosaure à plumes proche des oiseaux
    Oiseau,
}

pub struct Espece {
    pub nom: &'static str,
    /// début et fin, en millions d'années
    pub ma: (f32, f32),
    /// longueur (ou envergure pour les volants), en mètres
    pub longueur: f32,
    /// poids en tonnes
    pub poids: f32,
    pub regime: &'static str,
    pub lieu: &'static str,
    pub forme: Forme,
    pub fait: &'static str,
}

impl Espece {
    pub fn periode(&self) -> &'static str {
        let m = (self.ma.0 + self.ma.1) / 2.0;
        match m {
            x if x > 201.0 => "Trias",
            x if x > 145.0 => "Jurassique",
            _ => "Crétacé",
        }
    }
    pub fn dinosaure(&self) -> bool {
        !matches!(self.forme, Forme::Volant | Forme::Marin)
    }
}

use Forme::*;
pub const ESPECES: [Espece; 40] = [
    Espece { nom: "Tyrannosaurus", ma: (68.0, 66.0), longueur: 12.3, poids: 8.4, regime: "carnivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Sa morsure était l'une des plus puissantes de tous les animaux terrestres : elle pouvait broyer les os." },
    Espece { nom: "Triceratops", ma: (68.0, 66.0), longueur: 9.0, poids: 9.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Quadrupede, fait: "Trois cornes et une grande collerette osseuse ; il vivait à la même époque que le T. rex." },
    Espece { nom: "Velociraptor", ma: (75.0, 71.0), longueur: 2.0, poids: 0.015, regime: "carnivore", lieu: "Mongolie", forme: Oiseau, fait: "Bien plus petit que dans les films : la taille d'une grosse dinde, et couvert de plumes." },
    Espece { nom: "Stegosaurus", ma: (155.0, 145.0), longueur: 9.0, poids: 5.0, regime: "herbivore", lieu: "Amérique du Nord, Portugal", forme: Quadrupede, fait: "Des plaques sur le dos, des pointes au bout de la queue… et un cerveau de la taille d'une noix." },
    Espece { nom: "Brachiosaurus", ma: (154.0, 153.0), longueur: 22.0, poids: 40.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Sauropode, fait: "Ses pattes avant étaient plus longues que ses pattes arrière : il pouvait brouter à 9 m de haut." },
    Espece { nom: "Diplodocus", ma: (154.0, 152.0), longueur: 26.0, poids: 15.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Sauropode, fait: "Sa queue fine comme un fouet pouvait peut-être claquer plus vite que le son." },
    Espece { nom: "Spinosaurus", ma: (99.0, 93.0), longueur: 14.0, poids: 7.0, regime: "poissons", lieu: "Afrique du Nord (Égypte, Maroc)", forme: Bipede, fait: "Le plus long des grands carnivores ; une voile sur le dos, et il chassait dans l'eau." },
    Espece { nom: "Allosaurus", ma: (155.0, 145.0), longueur: 9.5, poids: 2.3, regime: "carnivore", lieu: "Amérique du Nord, Portugal", forme: Bipede, fait: "Le grand prédateur du Jurassique, bien avant le T. rex." },
    Espece { nom: "Ankylosaurus", ma: (68.0, 66.0), longueur: 8.0, poids: 6.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Quadrupede, fait: "Un vrai tank : couvert d'armure, avec une massue osseuse au bout de la queue." },
    Espece { nom: "Parasaurolophus", ma: (76.0, 73.0), longueur: 9.5, poids: 2.5, regime: "herbivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Sa longue crête creuse servait de trompette pour appeler les autres." },
    Espece { nom: "Iguanodon", ma: (126.0, 122.0), longueur: 10.0, poids: 3.5, regime: "herbivore", lieu: "Europe (Belgique, Angleterre)", forme: Bipede, fait: "Un des premiers dinosaures découverts ; on a d'abord cru que son pouce en pointe était une corne sur le nez." },
    Espece { nom: "Pachycephalosaurus", ma: (70.0, 66.0), longueur: 4.5, poids: 0.45, regime: "herbivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Son crâne en dôme faisait jusqu'à 25 cm d'épaisseur." },
    Espece { nom: "Argentinosaurus", ma: (96.0, 92.0), longueur: 35.0, poids: 70.0, regime: "herbivore", lieu: "Argentine", forme: Sauropode, fait: "Peut-être le plus lourd animal ayant jamais marché sur Terre : le poids de dix éléphants." },
    Espece { nom: "Giganotosaurus", ma: (99.0, 97.0), longueur: 12.5, poids: 7.0, regime: "carnivore", lieu: "Argentine", forme: Bipede, fait: "Aussi grand que le T. rex, mais il a vécu 30 millions d'années plus tôt." },
    Espece { nom: "Carnotaurus", ma: (72.0, 69.0), longueur: 8.0, poids: 1.5, regime: "carnivore", lieu: "Argentine", forme: Bipede, fait: "Deux cornes de taureau au-dessus des yeux et des bras encore plus minuscules que ceux du T. rex." },
    Espece { nom: "Compsognathus", ma: (150.0, 150.0), longueur: 1.0, poids: 0.003, regime: "carnivore", lieu: "Allemagne, France", forme: Oiseau, fait: "Un des plus petits dinosaures : la taille d'une poule." },
    Espece { nom: "Archaeopteryx", ma: (150.0, 148.0), longueur: 0.5, poids: 0.001, regime: "carnivore", lieu: "Allemagne", forme: Oiseau, fait: "Moitié dinosaure, moitié oiseau : des plumes et des ailes, mais aussi des dents et une longue queue osseuse." },
    Espece { nom: "Dilophosaurus", ma: (193.0, 193.0), longueur: 7.0, poids: 0.4, regime: "carnivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Deux crêtes sur la tête. Il ne crachait pas de venin, contrairement au film !" },
    Espece { nom: "Gallimimus", ma: (70.0, 70.0), longueur: 6.0, poids: 0.44, regime: "omnivore", lieu: "Mongolie", forme: Oiseau, fait: "Il ressemblait à une autruche géante et courait très vite." },
    Espece { nom: "Therizinosaurus", ma: (70.0, 70.0), longueur: 10.0, poids: 5.0, regime: "herbivore", lieu: "Mongolie", forme: Oiseau, fait: "Des griffes de plus de 50 cm… pour cueillir des feuilles !" },
    Espece { nom: "Plateosaurus", ma: (214.0, 204.0), longueur: 8.0, poids: 1.0, regime: "herbivore", lieu: "Europe (Allemagne, France, Suisse)", forme: Bipede, fait: "Un des premiers grands dinosaures ; on en a trouvé beaucoup en Europe." },
    Espece { nom: "Coelophysis", ma: (215.0, 208.0), longueur: 3.0, poids: 0.02, regime: "carnivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Léger et rapide ; on a trouvé des centaines de squelettes au même endroit." },
    Espece { nom: "Herrerasaurus", ma: (231.0, 229.0), longueur: 5.0, poids: 0.25, regime: "carnivore", lieu: "Argentine", forme: Bipede, fait: "Un des tout premiers dinosaures connus." },
    Espece { nom: "Eoraptor", ma: (231.0, 228.0), longueur: 1.0, poids: 0.01, regime: "omnivore", lieu: "Argentine", forme: Bipede, fait: "Un des plus anciens dinosaures : petit, rapide, il mangeait un peu de tout." },
    Espece { nom: "Microraptor", ma: (120.0, 120.0), longueur: 0.8, poids: 0.001, regime: "carnivore", lieu: "Chine", forme: Oiseau, fait: "Quatre ailes (bras et jambes) et des plumes noires brillantes, comme un corbeau." },
    Espece { nom: "Oviraptor", ma: (75.0, 75.0), longueur: 1.6, poids: 0.03, regime: "omnivore", lieu: "Mongolie", forme: Oiseau, fait: "Son nom veut dire « voleur d'œufs »… mais on a découvert qu'il couvait ses propres œufs." },
    Espece { nom: "Edmontosaurus", ma: (73.0, 66.0), longueur: 12.0, poids: 6.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Bipede, fait: "Un « bec de canard » avec des centaines de dents pour broyer les plantes." },
    Espece { nom: "Baryonyx", ma: (130.0, 125.0), longueur: 9.0, poids: 1.7, regime: "poissons", lieu: "Angleterre, Espagne", forme: Bipede, fait: "On a retrouvé des écailles de poisson dans son estomac." },
    Espece { nom: "Maiasaura", ma: (76.0, 76.0), longueur: 9.0, poids: 3.0, regime: "herbivore", lieu: "Amérique du Nord", forme: Bipede, fait: "« Le lézard bonne mère » : il vivait en colonies et nourrissait ses petits au nid." },
    Espece { nom: "Protoceratops", ma: (75.0, 71.0), longueur: 2.0, poids: 0.08, regime: "herbivore", lieu: "Mongolie", forme: Quadrupede, fait: "Un fossile célèbre le montre en plein combat avec un vélociraptor." },
    Espece { nom: "Kentrosaurus", ma: (152.0, 152.0), longueur: 4.5, poids: 1.0, regime: "herbivore", lieu: "Tanzanie", forme: Quadrupede, fait: "Un cousin du stégosaure, avec de longues pointes sur les épaules." },
    Espece { nom: "Amargasaurus", ma: (129.0, 122.0), longueur: 10.0, poids: 2.6, regime: "herbivore", lieu: "Argentine", forme: Sauropode, fait: "Deux rangées de longues épines sur le cou." },
    Espece { nom: "Utahraptor", ma: (135.0, 130.0), longueur: 6.0, poids: 0.5, regime: "carnivore", lieu: "Amérique du Nord", forme: Oiseau, fait: "Le plus grand des raptors, avec une griffe en faucille de 24 cm." },
    Espece { nom: "Deinonychus", ma: (115.0, 108.0), longueur: 3.4, poids: 0.07, regime: "carnivore", lieu: "Amérique du Nord", forme: Oiseau, fait: "C'est lui qui a servi de modèle aux « vélociraptors » des films." },
    Espece { nom: "Troodon", ma: (77.0, 77.0), longueur: 2.4, poids: 0.05, regime: "omnivore", lieu: "Amérique du Nord", forme: Oiseau, fait: "Un très gros cerveau pour sa taille : peut-être un des dinosaures les plus malins." },
    Espece { nom: "Ampelosaurus", ma: (72.0, 66.0), longueur: 15.0, poids: 8.0, regime: "herbivore", lieu: "France (Aude)", forme: Sauropode, fait: "Un dinosaure français ! Un sauropode avec des plaques osseuses dans la peau." },
    Espece { nom: "Pteranodon", ma: (86.0, 84.0), longueur: 6.0, poids: 0.025, regime: "poissons", lieu: "Amérique du Nord", forme: Volant, fait: "Pas un dinosaure mais un ptérosaure, un reptile volant : 6 m d'envergure et pas de dents." },
    Espece { nom: "Quetzalcoatlus", ma: (68.0, 66.0), longueur: 10.5, poids: 0.25, regime: "carnivore", lieu: "Amérique du Nord", forme: Volant, fait: "Pas un dinosaure : un ptérosaure aussi haut qu'une girafe, le plus grand animal volant connu." },
    Espece { nom: "Mosasaurus", ma: (82.0, 66.0), longueur: 13.0, poids: 10.0, regime: "carnivore", lieu: "Europe (Belgique, Pays-Bas), Amérique du Nord", forme: Marin, fait: "Pas un dinosaure : un lézard marin géant, cousin des varans. Découvert près de Maastricht." },
    Espece { nom: "Ichthyosaurus", ma: (200.0, 190.0), longueur: 2.5, poids: 0.1, regime: "poissons", lieu: "Europe", forme: Marin, fait: "Pas un dinosaure : un reptile marin qui ressemblait à un dauphin." },
];

/// Fiche Wikipédia chargée (texte + image).
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Wiki {
    texte: String,
    image: Option<std::path::PathBuf>,
}

fn charger_wiki(nom: &str) -> Result<Wiki, String> {
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(20)).user_agent("Outils (application de bureau ; github.com/poiscail/OutilsRust)").build();
    let j: serde_json::Value = agent.get(&format!("https://fr.wikipedia.org/api/rest_v1/page/summary/{nom}")).call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    let mut w = Wiki { texte: j["extract"].as_str().unwrap_or("").to_string(), image: None };
    if let Some(u) = j["thumbnail"]["source"].as_str() {
        if let Ok(r) = agent.get(u).call() {
            let mut b = vec![];
            let _ = std::io::Read::read_to_end(&mut r.into_reader(), &mut b);
            if let Ok(i) = image::load_from_memory(&b) {
                let d = crate::outil::racine().join("dinosaures");
                let _ = std::fs::create_dir_all(&d);
                let f = d.join(format!("{nom}.png"));
                if i.thumbnail(480, 480).save(&f).is_ok() {
                    w.image = Some(f);
                }
            }
        }
    }
    Ok(w)
}

/// Silhouette simple d'une forme, posée au sol en `pied`, longueur `l` pixels.
fn silhouette(p: &egui::Painter, f: Forme, pied: Pos2, l: f32, col: Color32) {
    let poly = |pts: &[(f32, f32)]| egui::Shape::convex_polygon(pts.iter().map(|(x, y)| Pos2::new(pied.x + x * l, pied.y - y * l)).collect(), col, Stroke::NONE);
    let trait_ = |a: (f32, f32), b: (f32, f32), e: f32| egui::Shape::line_segment([Pos2::new(pied.x + a.0 * l, pied.y - a.1 * l), Pos2::new(pied.x + b.0 * l, pied.y - b.1 * l)], Stroke::new((e * l).max(1.0), col));
    match f {
        Bipede | Oiseau => {
            p.add(poly(&[(0.25, 0.22), (0.62, 0.30), (0.66, 0.20), (0.30, 0.12)]));
            p.add(trait_((0.27, 0.18), (0.0, 0.12), 0.05));
            p.add(trait_((0.60, 0.26), (0.76, 0.31), 0.07));
            p.add(poly(&[(0.72, 0.36), (0.97, 0.33), (0.96, 0.27), (0.73, 0.27)]));
            p.add(trait_((0.58, 0.22), (0.66, 0.16), 0.02));
            p.add(trait_((0.45, 0.14), (0.42, 0.0), 0.04));
            p.add(trait_((0.52, 0.14), (0.55, 0.0), 0.04));
        }
        Sauropode => {
            p.add(poly(&[(0.30, 0.12), (0.62, 0.14), (0.60, 0.26), (0.34, 0.25)]));
            p.add(trait_((0.32, 0.18), (0.0, 0.08), 0.04));
            p.add(trait_((0.58, 0.22), (0.86, 0.42), 0.04));
            p.add(poly(&[(0.84, 0.40), (0.96, 0.43), (0.95, 0.40), (0.85, 0.38)]));
            for x in [0.36, 0.42, 0.52, 0.58] {
                p.add(trait_((x, 0.14), (x, 0.0), 0.035));
            }
        }
        Quadrupede => {
            p.add(poly(&[(0.25, 0.10), (0.70, 0.10), (0.72, 0.26), (0.30, 0.30)]));
            p.add(trait_((0.27, 0.18), (0.0, 0.10), 0.05));
            p.add(poly(&[(0.70, 0.12), (0.95, 0.14), (0.92, 0.26), (0.72, 0.24)]));
            for x in [0.32, 0.42, 0.58, 0.66] {
                p.add(trait_((x, 0.11), (x, 0.0), 0.05));
            }
        }
        Volant => {
            p.add(poly(&[(0.0, 0.32), (0.5, 0.42), (1.0, 0.32), (0.5, 0.36)]));
            p.add(trait_((0.5, 0.40), (0.62, 0.46), 0.02));
        }
        Marin => {
            p.add(poly(&[(0.05, 0.12), (0.5, 0.18), (0.95, 0.12), (0.5, 0.04)]));
            p.add(poly(&[(0.0, 0.18), (0.08, 0.12), (0.0, 0.06)]));
        }
    }
}

/// Bonhomme de `h` pixels de haut.
fn humain(p: &egui::Painter, pied: Pos2, h: f32, col: Color32) {
    let s = Stroke::new((h * 0.06).max(1.5), col);
    p.circle_filled(Pos2::new(pied.x, pied.y - h * 0.9), h * 0.1, col);
    p.line_segment([Pos2::new(pied.x, pied.y - h * 0.8), Pos2::new(pied.x, pied.y - h * 0.42)], s);
    p.line_segment([Pos2::new(pied.x, pied.y - h * 0.42), Pos2::new(pied.x - h * 0.12, pied.y)], s);
    p.line_segment([Pos2::new(pied.x, pied.y - h * 0.42), Pos2::new(pied.x + h * 0.12, pied.y)], s);
    p.line_segment([Pos2::new(pied.x - h * 0.16, pied.y - h * 0.62), Pos2::new(pied.x + h * 0.16, pied.y - h * 0.62)], s);
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Reglages {
    taille_cm: f32,
    quiz_meilleur: u32,
}

pub struct Dinosaures {
    choisi: usize,
    filtre: String,
    vue: usize,
    wiki: Arc<Mutex<HashMap<String, Wiki>>>,
    en_cours: Arc<Mutex<Vec<String>>>,
    textures: HashMap<String, egui::TextureHandle>,
    r: Reglages,
    quiz: Option<(usize, usize, Option<bool>)>,
    score: (u32, u32),
}

impl Dinosaures {
    pub fn new() -> Self {
        let mut r: Reglages = charger("dinosaures");
        if r.taille_cm < 50.0 {
            r.taille_cm = 150.0;
        }
        Dinosaures { choisi: 0, filtre: String::new(), vue: 0, wiki: Arc::new(Mutex::new(charger("dinosaures_wiki"))), en_cours: Arc::default(), textures: HashMap::new(), r, quiz: None, score: (0, 0) }
    }

    fn demander_wiki(&self, nom: &str) {
        if self.wiki.lock().unwrap().contains_key(nom) || self.en_cours.lock().unwrap().iter().any(|x| x == nom) {
            return;
        }
        self.en_cours.lock().unwrap().push(nom.to_string());
        let (w, e, n) = (self.wiki.clone(), self.en_cours.clone(), nom.to_string());
        std::thread::spawn(move || {
            if let Ok(x) = charger_wiki(&n) {
                let mut g = w.lock().unwrap();
                g.insert(n.clone(), x);
                enregistrer("dinosaures_wiki", &*g);
            }
            e.lock().unwrap().retain(|x| *x != n);
        });
    }

    fn fiche(&mut self, ui: &mut egui::Ui) {
        let e = &ESPECES[self.choisi];
        self.demander_wiki(e.nom);
        let w = self.wiki.lock().unwrap().get(e.nom).cloned();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(e.nom).size(26.0).strong());
            if !e.dinosaure() {
                ui.label(RichText::new("pas un dinosaure !").color(Color32::from_rgb(240, 160, 80)).strong());
            }
        });
        // téléphone : la fiche passe sous la photo
        ui.with_layout(if ui.available_width() < 600.0 { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) }, |ui| {
            if let Some(f) = w.as_ref().and_then(|w| w.image.clone()) {
                if !self.textures.contains_key(e.nom) {
                    if let Ok(i) = image::open(&f) {
                        let i = i.to_rgba8();
                        let t = ui.ctx().load_texture(e.nom, egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), Default::default());
                        self.textures.insert(e.nom.to_string(), t);
                    }
                }
                if let Some(t) = self.textures.get(e.nom) {
                    ui.add(egui::Image::new(t).max_width(260.0).max_height(220.0).corner_radius(8.0));
                }
            }
            ui.vertical(|ui| {
                let poids = if e.poids >= 1.0 { format!("{:.1} t", e.poids).replace(".0 t", " t") } else { format!("{:.0} kg", e.poids * 1000.0) };
                let mesure = if e.forme == Volant { "Envergure" } else { "Longueur" };
                egui::Grid::new("fiche_dino").num_columns(2).max_col_width(ui.available_width() - 100.0).show(ui, |ui| {
                    for (k, v) in [
                        ("Époque", format!("{} · il y a {}{} millions d'années", e.periode(), e.ma.0, if e.ma.0 != e.ma.1 { format!(" à {}", e.ma.1) } else { String::new() })),
                        (mesure, format!("{} m", e.longueur)),
                        ("Poids", poids),
                        ("Régime", e.regime.to_string()),
                        ("Trouvé en", e.lieu.to_string()),
                    ] {
                        ui.label(RichText::new(k).strong());
                        ui.label(v);
                        ui.end_row();
                    }
                });
                ui.label(RichText::new(format!("💡 {}", e.fait)).italics());
            });
        });
        // comparaison de taille
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("📏 À côté de toi").strong());
            ui.label("ta taille :");
            if ui.add(egui::DragValue::new(&mut self.r.taille_cm).range(80.0..=220.0).suffix(" cm")).changed() {
                enregistrer("dinosaures", &self.r);
            }
        });
        let (zone, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(760.0), 200.0), Sense::hover());
        let p = ui.painter_at(zone);
        p.rect_filled(zone, 6.0, Color32::from_rgb(220, 236, 246));
        let sol = zone.bottom() - 18.0;
        p.rect_filled(Rect::from_min_max(Pos2::new(zone.left(), sol), zone.max), 0.0, Color32::from_rgb(150, 190, 110));
        let toi = self.r.taille_cm / 100.0;
        let bus = 12.0;
        // échelle : tout doit tenir (dino + toi + bus si le dino est grand)
        let montrer_bus = e.longueur >= 6.0;
        let total = e.longueur + 1.5 + if montrer_bus { bus + 1.0 } else { 0.0 };
        let ech = ((zone.width() - 40.0) / total).min((sol - zone.top() - 10.0) / (e.longueur * 0.5).max(toi * 1.1));
        let x0 = zone.left() + 20.0;
        let hauteur_forme = |f: Forme| match f {
            Sauropode => 0.45,
            Volant => 0.46,
            _ => 0.36,
        };
        silhouette(&p, e.forme, Pos2::new(x0, sol), e.longueur * ech, Color32::from_rgb(90, 110, 80));
        let xt = x0 + e.longueur * ech + 0.8 * ech;
        humain(&p, Pos2::new(xt, sol), toi * ech, Color32::from_rgb(214, 51, 120));
        p.text(Pos2::new(xt, sol - toi * ech - 6.0), Align2::CENTER_BOTTOM, "toi", FontId::proportional(12.0), Color32::from_rgb(214, 51, 120));
        if montrer_bus {
            let xb = xt + 1.0 * ech;
            let r = Rect::from_min_size(Pos2::new(xb, sol - 3.0 * ech), Vec2::new(bus * ech, 2.8 * ech));
            p.rect_filled(r, 3.0, Color32::from_rgb(240, 190, 60));
            p.text(r.center(), Align2::CENTER_CENTER, "bus (12 m)", FontId::proportional(11.0), Color32::BLACK);
        }
        let h_dino = e.longueur * hauteur_forme(e.forme);
        p.text(Pos2::new(x0, sol - h_dino * ech - 4.0), Align2::LEFT_BOTTOM, format!("{} m", e.longueur), FontId::proportional(12.0), Color32::from_rgb(60, 70, 50));
        let fois = e.longueur / toi;
        ui.weak(if fois >= 1.5 { format!("Il est {:.0} fois plus long que toi.", fois) } else if fois <= 0.7 { format!("Il est {:.0} fois plus petit que toi.", 1.0 / fois) } else { "À peu près ta taille !".into() });
        if let Some(w) = w {
            if !w.texte.is_empty() {
                ui.add_space(4.0);
                ui.label(&w.texte);
                ui.weak("Texte et image : Wikipédia (licence CC BY-SA)");
            }
        } else if self.en_cours.lock().unwrap().iter().any(|x| x == e.nom) {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.weak("Chargement de la photo et du texte (Wikipédia)…");
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        }
    }

    fn frise(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("🕰 Frise du temps : clique sur un nom pour voir sa fiche").strong());
        let periodes = [("Trias", 252.0f32, 201.0f32, Color32::from_rgb(170, 120, 170)), ("Jurassique", 201.0, 145.0, Color32::from_rgb(90, 160, 200)), ("Crétacé", 145.0, 66.0, Color32::from_rgb(120, 180, 100))];
        let l = ui.available_width().min(900.0);
        let (zone, rep) = ui.allocate_exact_size(Vec2::new(l, 360.0), Sense::click());
        let p = ui.painter_at(zone);
        let x = |ma: f32| zone.left() + (252.0 - ma) / (252.0 - 60.0) * (l - 20.0);
        for (n, a, b, c) in periodes {
            let r = Rect::from_min_max(Pos2::new(x(a), zone.top()), Pos2::new(x(b), zone.top() + 26.0));
            p.rect_filled(r, 3.0, c);
            p.text(r.center(), Align2::CENTER_CENTER, n, FontId::proportional(13.0), Color32::WHITE);
            p.text(Pos2::new(x(a), zone.top() + 30.0), Align2::LEFT_TOP, format!("{a:.0}"), FontId::proportional(10.0), ui.visuals().weak_text_color());
        }
        p.text(Pos2::new(x(66.0), zone.top() + 30.0), Align2::CENTER_TOP, "66 : astéroïde", FontId::proportional(10.0), Color32::from_rgb(230, 80, 60));
        p.line_segment([Pos2::new(x(66.0), zone.top()), Pos2::new(x(66.0), zone.bottom())], Stroke::new(1.5_f32, Color32::from_rgb(230, 80, 60)));
        let mut idx: Vec<usize> = (0..ESPECES.len()).collect();
        idx.sort_by(|a, b| ESPECES[*b].ma.0.total_cmp(&ESPECES[*a].ma.0));
        let mut lignes: Vec<f32> = vec![];
        let mut zones: Vec<(Rect, usize)> = vec![];
        for k in idx {
            let e = &ESPECES[k];
            let xm = x((e.ma.0 + e.ma.1) / 2.0);
            let g = p.layout_no_wrap(e.nom.to_string(), FontId::proportional(11.0), Color32::WHITE);
            let w = g.size().x + 8.0;
            // près du bord droit : l'étiquette part vers la gauche
            let xm = xm.min(zone.right() - w - 2.0);
            // première ligne libre
            let ligne = lignes.iter().position(|fin| *fin < xm - 2.0).unwrap_or(lignes.len());
            if ligne == lignes.len() {
                lignes.push(0.0);
            }
            lignes[ligne] = xm + w;
            let r = Rect::from_min_size(Pos2::new(xm, zone.top() + 48.0 + ligne as f32 * 20.0), Vec2::new(w, 17.0));
            if r.bottom() > zone.bottom() {
                continue;
            }
            let col = if k == self.choisi { Color32::from_rgb(214, 51, 120) } else if e.dinosaure() { Color32::from_rgb(70, 90, 70) } else { Color32::from_rgb(130, 100, 60) };
            p.rect_filled(r, 4.0, col);
            p.galley(r.min + Vec2::new(4.0, 2.0), g, Color32::WHITE);
            zones.push((r, k));
        }
        if rep.clicked() {
            if let Some(h) = rep.interact_pointer_pos() {
                if let Some((_, k)) = zones.iter().find(|(r, _)| r.contains(h)) {
                    self.choisi = *k;
                    self.vue = 0;
                }
            }
        }
        ui.weak("En millions d'années avant aujourd'hui. Les dinosaures ont vécu plus de 160 millions d'années ; les humains existent depuis 0,3 million d'années.");
    }

    fn quiz(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("❓ Lequel est le plus grand ?").strong());
        let (a, b, rep) = *self.quiz.get_or_insert_with(|| {
            let a = crate::outil::hasard(ESPECES.len() as u64) as usize;
            let mut b = crate::outil::hasard(ESPECES.len() as u64) as usize;
            while b == a || (ESPECES[a].longueur - ESPECES[b].longueur).abs() < 0.3 {
                b = crate::outil::hasard(ESPECES.len() as u64) as usize;
            }
            (a, b, None)
        });
        ui.horizontal_wrapped(|ui| {
            for k in [a, b] {
                if ui.add_enabled(rep.is_none(), egui::Button::new(RichText::new(ESPECES[k].nom).size(18.0)).min_size(Vec2::new(200.0, 44.0))).clicked() {
                    let bon = ESPECES[k].longueur >= ESPECES[if k == a { b } else { a }].longueur;
                    self.score.1 += 1;
                    if bon {
                        self.score.0 += 1;
                    }
                    self.quiz = Some((a, b, Some(bon)));
                }
            }
        });
        if let Some(bon) = rep {
            ui.label(RichText::new(if bon { "✔ Bravo !" } else { "✖ Raté !" }).size(18.0).color(if bon { Color32::from_rgb(90, 200, 110) } else { Color32::from_rgb(230, 90, 80) }));
            ui.label(format!("{} : {} m · {} : {} m", ESPECES[a].nom, ESPECES[a].longueur, ESPECES[b].nom, ESPECES[b].longueur));
            if ui.button("➡ Suivant").clicked() {
                self.quiz = None;
            }
        }
        ui.label(format!("Score : {} / {}", self.score.0, self.score.1));
    }
}

impl Outil for Dinosaures {
    fn nom(&self) -> &'static str {
        "🦖 Dinosaures"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("🦖 Dinosaures");
            ui.selectable_value(&mut self.vue, 0, "📖 Fiches");
            ui.selectable_value(&mut self.vue, 1, "🕰 Frise du temps");
            ui.selectable_value(&mut self.vue, 2, "❓ Quiz");
        });
        match self.vue {
            1 => {
                self.frise(ui);
                return;
            }
            2 => {
                self.quiz(ui);
                return;
            }
            _ => {}
        }
        let large = ui.available_width() > 700.0;
        let liste = |s: &mut Self, ui: &mut egui::Ui| {
            ui.add(egui::TextEdit::singleline(&mut s.filtre).hint_text("🔎 chercher").desired_width(180.0));
            egui::ScrollArea::vertical().id_salt("liste_dinos").max_height(if large { ui.available_height() } else { 160.0 }).show(ui, |ui| {
                let f = s.filtre.to_lowercase();
                for (k, e) in ESPECES.iter().enumerate() {
                    if !f.is_empty() && !e.nom.to_lowercase().contains(&f) && !e.lieu.to_lowercase().contains(&f) && !e.periode().to_lowercase().contains(&f) {
                        continue;
                    }
                    let icone = match e.forme {
                        Volant => "🪽",
                        Marin => "🌊",
                        _ if e.regime == "carnivore" || e.regime == "poissons" => "🥩",
                        _ => "🌿",
                    };
                    if ui.selectable_label(s.choisi == k, format!("{icone} {}", e.nom)).clicked() {
                        s.choisi = k;
                    }
                }
            });
        };
        if large {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(200.0);
                    liste(self, ui);
                });
                ui.separator();
                ui.vertical(|ui| egui::ScrollArea::vertical().id_salt("fiche_dino_d").show(ui, |ui| self.fiche(ui)));
            });
        } else {
            liste(self, ui);
            ui.separator();
            self.fiche(ui);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn especes() {
        assert_eq!(ESPECES.iter().find(|e| e.nom == "Tyrannosaurus").unwrap().periode(), "Crétacé");
        assert_eq!(ESPECES.iter().find(|e| e.nom == "Stegosaurus").unwrap().periode(), "Jurassique");
        assert_eq!(ESPECES.iter().find(|e| e.nom == "Plateosaurus").unwrap().periode(), "Trias");
        assert!(!ESPECES.iter().find(|e| e.nom == "Pteranodon").unwrap().dinosaure());
        for e in &ESPECES {
            assert!(e.ma.0 >= e.ma.1 && e.ma.0 <= 252.0 && e.ma.1 >= 66.0, "{}", e.nom);
            assert!(e.longueur > 0.0 && e.poids > 0.0 && !e.fait.is_empty(), "{}", e.nom);
        }
        let mut noms: Vec<&str> = ESPECES.iter().map(|e| e.nom).collect();
        noms.sort();
        noms.dedup();
        assert_eq!(noms.len(), ESPECES.len());
    }
}
