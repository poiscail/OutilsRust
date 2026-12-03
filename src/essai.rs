//! Testeur automatique de tous les outils (PC, Linux et téléphone) : chaque outil est ouvert sans
//! fenêtre, sur plusieurs images, comme si on le regardait. On note ceux qui plantent, ceux qui
//! bloquent ou sont lents, et ceux qui dépassent de l'écran (téléphone).
//!
//! Lancé par les tests ignorés `tous_les_outils` :
//! `cargo test --release tous_les_outils -- --ignored --nocapture`
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Un outil à essayer : son nom et de quoi l'afficher.
pub type AEssayer<'a> = (String, Box<dyn FnMut(&mut egui::Ui) + 'a>);

#[derive(Debug, Default)]
pub struct Rapport {
    pub essayes: usize,
    pub plantages: Vec<(String, String)>,
    /// (outil, image la plus lente en ms)
    pub lents: Vec<(String, u128)>,
    /// (outil, largeur occupée, largeur de l'écran, textes qui dépassent)
    pub deborde: Vec<(String, f32, f32, Vec<String>)>,
}

impl Rapport {
    pub fn texte(&self) -> String {
        let mut s = format!("{} outils essayés\n", self.essayes);
        s += &format!("\n💥 {} planté(s) :\n", self.plantages.len());
        for (n, e) in &self.plantages {
            s += &format!("  - {n} : {e}\n");
        }
        s += &format!("\n🐢 {} lent(s) (une image a pris plus de 400 ms) :\n", self.lents.len());
        for (n, ms) in &self.lents {
            s += &format!("  - {n} : {ms} ms\n");
        }
        if !self.deborde.is_empty() {
            s += &format!("\n↔ {} dépasse(nt) de l'écran :\n", self.deborde.len());
            for (n, l, e, t) in &self.deborde {
                s += &format!("  - {n} : {l:.0} px pour un écran de {e:.0} px");
                if !t.is_empty() {
                    s += &format!(" (dépasse : {})", t.join(" | "));
                }
                s += "\n";
            }
        }
        s
    }
}

fn message(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "erreur inconnue".into())
}

/// Essaie chaque outil sur `images` images d'un écran de `largeur` × `hauteur` points.
/// `largeur_max` : si donnée, signale les outils plus larges que l'écran (téléphone).
pub fn essayer(outils: Vec<AEssayer>, images: usize, largeur: f32, hauteur: f32, largeur_max: Option<f32>) -> Rapport {
    let mut r = Rapport::default();
    // chien de garde : un outil qui bloque plus de 90 s arrête tout en disant lequel
    let en_cours: Arc<Mutex<(String, Instant)>> = Arc::new(Mutex::new((String::new(), Instant::now())));
    let fini = Arc::new(AtomicBool::new(false));
    {
        let (e, f) = (en_cours.clone(), fini.clone());
        std::thread::spawn(move || {
            while !f.load(Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
                let (n, t) = e.lock().unwrap().clone();
                if !n.is_empty() && t.elapsed() > Duration::from_secs(90) {
                    eprintln!("\n⛔ BLOQUÉ depuis 90 s dans « {n} » : l'outil fige l'interface.");
                    std::process::exit(3);
                }
            }
        });
    }
    // les plantages sont attrapés : pas besoin du message par défaut à chaque fois
    let crochet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (nom, mut f) in outils {
        r.essayes += 1;
        eprintln!("… {nom}");
        let ctx = egui::Context::default();
        let mut pire = 0u128;
        let mut large = 0.0f32;
        let mut largeur_ecran = largeur;
        let mut fautifs: Vec<String> = vec![];
        for k in 0..images {
            *en_cours.lock().unwrap() = (nom.clone(), Instant::now());
            let entree = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(largeur, hauteur))), time: Some(k as f64 * 0.05), ..Default::default() };
            let t0 = Instant::now();
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let sortie = ctx.run(entree, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        // comme l'appli du téléphone : largeur limitée, défilement si ça dépasse
                        let dispo = ui.available_width();
                        largeur_ecran = dispo;
                        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                            ui.set_max_width(dispo);
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                            let debut = ui.min_rect().left();
                            f(ui);
                            large = large.max(ui.min_rect().right() - debut);
                        });
                    });
                });
                // ce qui dépasse à droite : les textes dessinés au-delà de l'écran
                if largeur_max.is_some() && fautifs.is_empty() {
                    let bord = largeur_ecran + 8.0 + 12.0;
                    // le plus haut élément qui sort à droite : c'est en général le vrai coupable
                    let haut = sortie.shapes.iter().map(|c| c.shape.visual_bounding_rect()).filter(|r| r.is_finite() && r.right() > bord && r.width() < 4000.0).min_by(|a, b| a.top().total_cmp(&b.top()));
                    if let Some(h) = haut {
                        fautifs.push(format!("y={:.0} x={:.0}..{:.0}", h.top(), h.left(), h.right()));
                        for c in &sortie.shapes {
                            if let egui::epaint::Shape::Text(t) = &c.shape {
                                let r = c.shape.visual_bounding_rect();
                                let txt: String = t.galley.text().chars().take(30).collect();
                                if (r.center().y - h.center().y).abs() < h.height().max(20.0) / 2.0 + 4.0 && !txt.trim().is_empty() && fautifs.len() < 6 {
                                    fautifs.push(txt);
                                }
                            }
                        }
                    }
                }
            }));
            // la première image peut charger des données : on la juge moins sévèrement
            let ms = t0.elapsed().as_millis();
            if k > 0 {
                pire = pire.max(ms);
            } else if ms > 3000 {
                pire = pire.max(ms);
            }
            if let Err(e) = res {
                r.plantages.push((nom.clone(), message(e)));
                break;
            }
            // laisse les fils de fond avancer un peu (téléchargements, calculs)
            if k == 0 {
                std::thread::sleep(Duration::from_millis(30));
            }
        }
        if pire > 400 {
            r.lents.push((nom.clone(), pire));
        }
        if largeur_max.is_some() && large > largeur_ecran + 12.0 {
            r.deborde.push((nom.clone(), large, largeur_ecran, fautifs.clone()));
        }
    }
    std::panic::set_hook(crochet);
    fini.store(true, Relaxed);
    *en_cours.lock().unwrap() = (String::new(), Instant::now());
    r
}

/// Dossier personnel jetable pour l'essai (pour ne rien écrire dans les vrais réglages).
pub fn dossier_jetable() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("outils_essai_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&d);
    d
}
