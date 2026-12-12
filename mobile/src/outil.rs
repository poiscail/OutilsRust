//! Socle des outils, version téléphone : mêmes catégories et même trait que sur PC, réglages dans
//! le dossier privé de l'appli.
use eframe::egui;
use serde::{de::DeserializeOwned, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub enum Cat {
    Jeux,
    Minecraft,
    Fichiers,
    Systeme,
    Reseau,
    Quotidien,
    Creatif,
    Fun,
}

pub trait Outil {
    fn nom(&self) -> &'static str;
    fn cat(&self) -> Cat;
    fn ui(&mut self, ui: &mut egui::Ui);
    fn tic(&mut self, _ctx: &egui::Context) {}
    fn resume(&self) -> Option<String> {
        None
    }
}

/// Outil à ouvrir (par son nom) : un outil peut passer la main à un autre.
pub static OUVRIR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Dossier privé de l'appli (donné par Android au démarrage).
pub static DOSSIER: OnceLock<PathBuf> = OnceLock::new();

pub fn chemin(nom: &str) -> PathBuf {
    DOSSIER.get().cloned().unwrap_or_else(|| PathBuf::from(".")).join(format!("{nom}.json"))
}

pub fn charger<T: DeserializeOwned + Default>(nom: &str) -> T {
    std::fs::read_to_string(chemin(nom)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn enregistrer<T: Serialize>(nom: &str, v: &T) {
    let f = chemin(nom);
    let _ = std::fs::create_dir_all(f.parent().unwrap());
    if let Ok(s) = serde_json::to_string_pretty(v) {
        // fichier temporaire puis renommage : une coupure ne laisse jamais un fichier à moitié écrit
        let tmp = f.with_extension("tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

pub fn jeu_actif() -> Option<String> {
    None
}

pub fn hasard(n: u64) -> u64 {
    let mut b = [0u8; 8];
    let _ = getrandom::getrandom(&mut b);
    if n == 0 { 0 } else { u64::from_le_bytes(b) % n }
}

/// Fichiers de réglages remplacés par une synchronisation (PC ↔ téléphone) : l'outil les relit.
static A_RECHARGER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn recharger_synchro(nom: &str) {
    if let Ok(mut v) = A_RECHARGER.lock() {
        v.push(nom.to_string());
    }
}

/// Vrai (une fois) si le fichier `nom` vient d'être remplacé.
pub fn a_recharger(nom: &str) -> bool {
    let Ok(mut v) = A_RECHARGER.lock() else { return false };
    let avant = v.len();
    v.retain(|x| x != nom);
    v.len() != avant
}

/// Ouvrir un dossier : pas d'explorateur de fichiers à piloter sur téléphone (le bouton est caché).
pub fn ouvrir(_p: &std::path::Path) {}

/// Dossier des fichiers de l'appli (images gardées, etc.).
pub fn racine() -> PathBuf {
    DOSSIER.get().cloned().unwrap_or_else(|| PathBuf::from("."))
}

/// Ajoute un curseur. Dans une rangée qui passe à la ligne (`horizontal_wrapped`), egui ne fait pas
/// passer un curseur à la ligne tout seul : il dépasserait de l'écran du téléphone. On le fait ici.
pub fn curseur(ui: &mut egui::Ui, c: egui::Slider) -> egui::Response {
    let l = *ui.layout();
    let reste = ui.available_size_before_wrap().x;
    if l.main_wrap && l.main_dir == egui::Direction::LeftToRight && reste < ui.spacing().slider_width + 140.0 && reste < ui.max_rect().width() - 1.0 {
        ui.end_row();
    }
    ui.add(c)
}
