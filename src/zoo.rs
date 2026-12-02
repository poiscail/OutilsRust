//! Zoo des processus (978) : chaque programme ouvert devient un animal dans un enclos. Sa taille suit la mémoire
//! utilisée, sa vitesse suit le processeur ; un animal qui ne fait rien dort.
use crate::outil::{Cat, Outil};
use eframe::egui::{self, Color32, FontId, Pos2, RichText, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ANIMAUX: [&str; 36] = ["🐶", "🐱", "🐭", "🐹", "🐰", "🦊", "🐻", "🐼", "🐨", "🐯", "🦁", "🐮", "🐷", "🐸", "🐵", "🐔", "🐧", "🐦", "🦆", "🦉", "🦇", "🐺", "🐗", "🐴", "🦄", "🐝", "🐛", "🦋", "🐌", "🐞", "🐢", "🐍", "🦎", "🦖", "🐙", "🦀"];

const CONNUS: [(&str, &str); 24] = [
    ("chrome", "🦊"), ("msedge", "🐬"), ("firefox", "🦊"), ("brave", "🦁"), ("opera", "🐙"), ("explorer", "🐘"), ("discord", "🐦"), ("steam", "🐉"),
    ("code", "🐙"), ("outils", "🐱"), ("spotify", "🐸"), ("javaw", "🐷"), ("minecraft", "🐷"), ("robloxplayerbeta", "🦖"), ("teams", "🐝"), ("whatsapp", "🐢"),
    ("winword", "🐳"), ("excel", "🐊"), ("powerpnt", "🦩"), ("obs64", "🦉"), ("vlc", "🐯"), ("svchost", "🐜"), ("msmpeng", "🦔"), ("dwm", "🦚"),
];

const NAVIGATEURS: [&str; 6] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi"];
const JEUX: [&str; 12] = ["steam", "steamwebhelper", "epicgameslauncher", "javaw", "minecraft", "robloxplayerbeta", "fortniteclient-win64-shipping", "battle.net", "riotclientservices", "leagueclient", "eadesktop", "ubisoftconnect"];
const WINDOWS: [&str; 30] = [
    "svchost", "csrss", "wininit", "winlogon", "services", "lsass", "smss", "dwm", "explorer", "sihost", "taskhostw", "runtimebroker", "searchhost", "startmenuexperiencehost", "ctfmon",
    "fontdrvhost", "spoolsv", "msmpeng", "securityhealthservice", "audiodg", "conhost", "dllhost", "wudfhost", "lsaiso", "registry", "memory compression", "system", "textinputhost", "shellexperiencehost", "searchindexer",
];

pub fn nom_court(n: &str) -> String {
    n.to_lowercase().trim_end_matches(".exe").to_string()
}

pub fn animal(nom: &str) -> &'static str {
    let n = nom_court(nom);
    if let Some((_, a)) = CONNUS.iter().find(|(k, _)| *k == n) {
        return a;
    }
    let h = n.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    ANIMAUX[h as usize % ANIMAUX.len()]
}

/// 0 navigateurs, 1 jeux, 2 Windows, 3 autres.
pub fn enclos(nom: &str) -> usize {
    let n = nom_court(nom);
    if NAVIGATEURS.contains(&n.as_str()) {
        0
    } else if JEUX.contains(&n.as_str()) {
        1
    } else if WINDOWS.contains(&n.as_str()) || n.starts_with("microsoft.") || n.ends_with("host") || n.ends_with("svc") || n.ends_with("service") {
        2
    } else {
        3
    }
}

const ENCLOS: [(&str, Color32); 4] = [("🌐 Navigateurs", Color32::from_rgb(38, 58, 44)), ("🎮 Jeux", Color32::from_rgb(58, 44, 30)), ("🪟 Windows", Color32::from_rgb(34, 44, 62)), ("📦 Autres programmes", Color32::from_rgb(52, 40, 58))];

#[derive(Clone)]
struct Bete {
    nom: String,
    nombre: usize,
    cpu: f32,
    ram: u64,
    pos: Pos2,
    vit: Vec2,
    vu: bool,
}

pub struct Zoo {
    regarde: Arc<Mutex<Instant>>,
    donnees: Arc<Mutex<Vec<(String, usize, f32, u64)>>>,
    betes: HashMap<String, Bete>,
    choisi: Option<String>,
    confirmer: bool,
    message: String,
    dernier: Instant,
}

impl Zoo {
    pub fn new() -> Self {
        let d: Arc<Mutex<Vec<(String, usize, f32, u64)>>> = Arc::default();
        let d2 = d.clone();
        let regarde = Arc::new(Mutex::new(Instant::now()));
        let r2 = regarde.clone();
        std::thread::spawn(move || {
            let coeurs = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
            let mut avant = crate::systeme5::instantane();
            let mut t0 = Instant::now();
            loop {
                std::thread::sleep(Duration::from_secs(2));
                // en pause quand le zoo n'est pas affiché
                if r2.lock().unwrap().elapsed() > Duration::from_secs(5) {
                    continue;
                }
                let apres = crate::systeme5::instantane();
                let dt = t0.elapsed().as_secs_f64();
                t0 = Instant::now();
                let mut g: HashMap<String, (usize, f32, u64)> = HashMap::new();
                for (pid, (n, t, ram)) in &apres {
                    if *pid <= 4 {
                        continue;
                    }
                    let cpu = avant.get(pid).map(|a| crate::systeme5::pourcent(a.1, *t, dt, coeurs)).unwrap_or(0.0);
                    let e = g.entry(n.clone()).or_default();
                    e.0 += 1;
                    e.1 += cpu;
                    e.2 += ram;
                }
                avant = apres;
                *d2.lock().unwrap() = g.into_iter().map(|(n, (k, c, r))| (n, k, c, r)).collect();
            }
        });
        Zoo { regarde, donnees: d, betes: HashMap::new(), choisi: None, confirmer: false, message: String::new(), dernier: Instant::now() }
    }
}

fn taille(ram: u64) -> f32 {
    (14.0 + ((ram as f32) / 1_048_576.0).sqrt() * 1.3).clamp(16.0, 64.0)
}

impl Outil for Zoo {
    fn nom(&self) -> &'static str {
        "🦁 Zoo des processus"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Zoo des processus");
        ui.weak("Chaque programme ouvert est un animal. Plus il prend de mémoire, plus il est gros ; plus il travaille, plus il court. 💤 = il dort (il ne fait rien). Clique sur un animal pour le connaître.");
        *self.regarde.lock().unwrap() = Instant::now();
        let dt = self.dernier.elapsed().as_secs_f32().min(0.1);
        self.dernier = Instant::now();
        let donnees = self.donnees.lock().unwrap().clone();
        let zone = ui.available_rect_before_wrap();
        let hauteur = (ui.available_height() - 110.0).max(320.0);
        let (rect, rep) = ui.allocate_exact_size(Vec2::new(zone.width(), hauteur), Sense::click());
        let p = ui.painter_at(rect);
        let cases: Vec<egui::Rect> = (0..4).map(|i| {
            let (c, l) = (i % 2, i / 2);
            egui::Rect::from_min_size(rect.min + Vec2::new(c as f32 * rect.width() / 2.0, l as f32 * rect.height() / 2.0), Vec2::new(rect.width() / 2.0, rect.height() / 2.0)).shrink(4.0)
        }).collect();
        for (i, (n, c)) in ENCLOS.iter().enumerate() {
            p.rect_filled(cases[i], 10.0, *c);
            p.rect_stroke(cases[i], 10.0, Stroke::new(3.0f32, Color32::from_rgb(120, 90, 60)), egui::StrokeKind::Inside);
            p.text(cases[i].left_top() + Vec2::new(10.0, 6.0), egui::Align2::LEFT_TOP, *n, FontId::proportional(14.0), Color32::from_gray(200));
        }
        for b in self.betes.values_mut() {
            b.vu = false;
        }
        for (nom, nombre, cpu, ram) in &donnees {
            let e = enclos(nom);
            let case = cases[e];
            let b = self.betes.entry(nom.clone()).or_insert_with(|| {
                let h = nom.bytes().fold(7u64, |h, x| h.wrapping_mul(31).wrapping_add(x as u64));
                Bete { nom: nom.clone(), nombre: 0, cpu: 0.0, ram: 0, pos: case.min + Vec2::new(30.0 + (h % 1000) as f32 / 1000.0 * (case.width() - 60.0), 40.0 + ((h >> 10) % 1000) as f32 / 1000.0 * (case.height() - 70.0)), vit: Vec2::angled((h % 628) as f32 / 100.0), vu: true }
            });
            b.nombre = *nombre;
            b.cpu = *cpu;
            b.ram = *ram;
            b.vu = true;
        }
        self.betes.retain(|_, b| b.vu || donnees.is_empty());
        let mut survol = None;
        let souris = rep.hover_pos();
        let mut tries: Vec<&mut Bete> = self.betes.values_mut().collect();
        tries.sort_by_key(|b| b.ram);
        for b in tries {
            let case = cases[enclos(&b.nom)];
            let t = taille(b.ram);
            let vitesse = if b.cpu < 0.1 { 0.0 } else { 15.0 + b.cpu.min(50.0) * 6.0 };
            if vitesse > 0.0 {
                if crate::outil::hasard(60) == 0 {
                    b.vit = b.vit.rot90() * if crate::outil::hasard(2) == 0 { 1.0 } else { -1.0 };
                }
                b.pos += b.vit.normalized() * vitesse * dt;
            }
            let interieur = case.shrink2(Vec2::new(t / 2.0 + 4.0, t / 2.0 + 4.0)).translate(Vec2::new(0.0, 10.0));
            if b.pos.x < interieur.left() || b.pos.x > interieur.right() {
                b.vit.x = -b.vit.x;
            }
            if b.pos.y < interieur.top() || b.pos.y > interieur.bottom() {
                b.vit.y = -b.vit.y;
            }
            b.pos = b.pos.clamp(interieur.min, interieur.max.max(interieur.min));
            let choisi = self.choisi.as_deref() == Some(b.nom.as_str());
            if choisi {
                p.circle_stroke(b.pos, t * 0.65, Stroke::new(2.0f32, Color32::YELLOW));
            }
            let miroir = b.vit.x > 0.0;
            p.text(b.pos, egui::Align2::CENTER_CENTER, animal(&b.nom), FontId::proportional(t), if miroir { Color32::WHITE } else { Color32::from_gray(235) });
            if vitesse == 0.0 {
                p.text(b.pos + Vec2::new(t * 0.4, -t * 0.5), egui::Align2::LEFT_BOTTOM, "💤", FontId::proportional(t * 0.35), Color32::LIGHT_BLUE);
            }
            if b.nombre > 1 {
                p.text(b.pos + Vec2::new(t * 0.35, t * 0.3), egui::Align2::LEFT_TOP, format!("×{}", b.nombre), FontId::proportional(11.0), Color32::from_gray(220));
            }
            if souris.is_some_and(|s| s.distance(b.pos) < t * 0.6) {
                survol = Some(b.nom.clone());
            }
        }
        if let Some(n) = &survol {
            if let Some(b) = self.betes.get(n) {
                rep.clone().on_hover_text(format!("{} {}\n{} fenêtre(s) ou morceau(x)\nProcesseur : {:.1} %\nMémoire : {}", animal(n), n, b.nombre, b.cpu, crate::disque::taille_lisible(b.ram)));
            }
        }
        if rep.clicked() {
            self.choisi = survol;
            self.confirmer = false;
            self.message.clear();
        }
        // fiche de l'animal choisi
        ui.horizontal_wrapped(|ui| {
            if let Some(b) = self.choisi.as_ref().and_then(|n| self.betes.get(n)).cloned() {
                ui.label(RichText::new(format!("{} {}", animal(&b.nom), b.nom)).size(18.0).strong());
                ui.label(format!("· {:.1} % du processeur · {} · {} morceau(x)", b.cpu, crate::disque::taille_lisible(b.ram), b.nombre));
                if enclos(&b.nom) != 2 && nom_court(&b.nom) != "outils" {
                    if !self.confirmer {
                        if ui.button("🚪 Le faire sortir du zoo (fermer)").clicked() {
                            self.confirmer = true;
                        }
                    } else {
                        ui.colored_label(Color32::from_rgb(240, 170, 60), "Le travail non enregistré sera perdu.");
                        if ui.button("✅ Oui, fermer").clicked() {
                            let ok = {
                                use std::os::windows::process::CommandExt;
                                std::process::Command::new("taskkill").args(["/IM", &b.nom, "/T"]).creation_flags(0x0800_0000).status().is_ok_and(|s| s.success())
                            };
                            self.message = if ok { format!("👋 {} est rentré chez lui.", b.nom) } else { format!("{} ne veut pas partir (il faut peut-être les droits d'administrateur).", b.nom) };
                            self.confirmer = false;
                            self.choisi = None;
                        }
                        if ui.button("Non").clicked() {
                            self.confirmer = false;
                        }
                    }
                } else {
                    ui.weak("(animal de Windows : il doit rester)");
                }
            } else {
                let gros = self.betes.values().max_by_key(|b| b.ram);
                let rapide = self.betes.values().max_by(|a, b| a.cpu.total_cmp(&b.cpu));
                if let (Some(g), Some(r)) = (gros, rapide) {
                    ui.label(format!("🏆 Le plus gros : {} {} ({})", animal(&g.nom), g.nom, crate::disque::taille_lisible(g.ram)));
                    ui.separator();
                    ui.label(format!("⚡ Le plus rapide : {} {} ({:.1} %)", animal(&r.nom), r.nom, r.cpu));
                    ui.separator();
                    ui.label(format!("{} espèces au zoo", self.betes.len()));
                }
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if donnees.is_empty() {
            p.text(rect.center(), egui::Align2::CENTER_CENTER, "Les animaux arrivent…", FontId::proportional(18.0), Color32::GRAY);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animaux() {
        assert_eq!(animal("chrome.exe"), "🦊");
        assert_eq!(animal("Inconnu.exe"), animal("inconnu.EXE"));
        assert_eq!(enclos("msedge.exe"), 0);
        assert_eq!(enclos("svchost.exe"), 2);
        assert_eq!(enclos("Notepad.exe"), 3);
        assert!(taille(10 * 1_073_741_824) <= 64.0);
    }
}
