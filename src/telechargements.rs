//! Gestionnaire de téléchargements (PC, Linux, téléphone) : pause / reprise, même après avoir fermé Outils.
use crate::outil::{charger, enregistrer, ouvrir, Cat, Outil};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn telechargements() -> PathBuf {
    #[cfg(target_os = "android")]
    let d = crate::commun::dossier_outils(); // Download/Outils, ou le dossier de l'appli sans l'accès aux fichiers
    #[cfg(not(target_os = "android"))]
    let d = PathBuf::from(std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default()).join("Downloads");
    d
}

fn taille(o: u64) -> String {
    let u = ["o", "Ko", "Mo", "Go", "To"];
    let mut x = o as f64;
    let mut i = 0;
    while x >= 1024.0 && i < u.len() - 1 {
        x /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{o} o") } else { format!("{x:.1} {}", u[i]) }
}
// ---------------------------------------------------------------------------------------------------
// 41 · Gestionnaire de téléchargements
// ---------------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum EtatDl {
    Attente,
    EnCours,
    Pause,
    Fini,
    Erreur(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Dl {
    #[serde(default)]
    pub id: u64,
    pub url: String,
    pub dest: PathBuf,
    pub total: u64,
    pub recu: u64,
    pub etat: EtatDl,
    #[serde(skip)]
    pub vitesse: f64,
}

/// Nom du fichier : Content-Disposition, sinon fin de l'URL (sans paramètres, décodée).
pub fn nom_fichier(url: &str, disposition: Option<&str>) -> String {
    if let Some(d) = disposition {
        if let Some(c) = regex::Regex::new(r#"(?i)filename\*=UTF-8''([^;]+)"#).unwrap().captures(d) {
            return decoder_url(c[1].trim());
        }
        if let Some(c) = regex::Regex::new(r#"(?i)filename="?([^";]+)"?"#).unwrap().captures(d) {
            return c[1].trim().to_string();
        }
    }
    let chemin = url.split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
    let n = decoder_url(chemin.rsplit('/').next().unwrap_or(""));
    if n.is_empty() || chemin.matches('/').count() <= 2 { "telechargement".into() } else { n }
}

pub fn decoder_url(s: &str) -> String {
    let b = s.as_bytes();
    let mut v = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(x) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                v.push(x);
                i += 3;
                continue;
            }
        }
        v.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    let n = String::from_utf8_lossy(&v).into_owned();
    n.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect()
}

fn libre(p: PathBuf) -> PathBuf {
    if !p.exists() && !PathBuf::from(format!("{}.part", p.display())).exists() {
        return p;
    }
    let (s, e) = (p.file_stem().unwrap_or_default().to_string_lossy().into_owned(), p.extension().map(|x| format!(".{}", x.to_string_lossy())).unwrap_or_default());
    (2..).map(|i| p.with_file_name(format!("{s} ({i}){e}"))).find(|q| !q.exists() && !PathBuf::from(format!("{}.part", q.display())).exists()).unwrap()
}

type Liste = Arc<Mutex<Vec<Dl>>>;

fn sauver(l: &[Dl]) {
    let v: Vec<&Dl> = l.iter().filter(|d| d.etat != EtatDl::Fini).collect();
    enregistrer("telechargements", &v);
}

/// Modifie le téléchargement `id` (s'il est encore dans la liste).
fn avec(l: &Liste, id: u64, f: impl FnOnce(&mut Dl)) {
    if let Some(d) = l.lock().unwrap().iter_mut().find(|d| d.id == id) {
        f(d);
    }
}

fn telecharger(l: Liste, id: u64, arret: Arc<AtomicBool>) {
    let Some((url, dest)) = l.lock().unwrap().iter().find(|d| d.id == id).map(|x| (x.url.clone(), x.dest.clone())) else { return };
    let part = PathBuf::from(format!("{}.part", dest.display()));
    let recu = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    let r = (|| -> Result<(), String> {
        let ag = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(60)).user_agent("Mozilla/5.0 Outils").build();
        let mut req = ag.get(&url);
        if recu > 0 {
            req = req.set("Range", &format!("bytes={recu}-"));
        }
        let rep = req.call().map_err(|e| e.to_string())?;
        let reprise = rep.status() == 206;
        let longueur: u64 = rep.header("Content-Length").and_then(|x| x.parse().ok()).unwrap_or(0);
        let mut deja = if reprise { recu } else { 0 };
        avec(&l, id, |d| {
            d.total = if longueur > 0 { deja + longueur } else { 0 };
            d.recu = deja;
        });
        let mut f = std::fs::OpenOptions::new().create(true).write(true).append(reprise).truncate(!reprise).open(&part).map_err(|e| e.to_string())?;
        let mut lecteur = rep.into_reader();
        let mut buf = vec![0u8; 256 << 10];
        let (mut t0, mut o0) = (std::time::Instant::now(), deja);
        loop {
            if arret.load(Relaxed) {
                f.flush().ok();
                return Err("pause".into());
            }
            let n = lecteur.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            deja += n as u64;
            let dt = t0.elapsed().as_secs_f64();
            let v = (dt > 1.0).then(|| (deja - o0) as f64 / dt);
            avec(&l, id, |d| {
                d.recu = deja;
                if let Some(v) = v {
                    d.vitesse = v;
                }
            });
            if v.is_some() {
                t0 = std::time::Instant::now();
                o0 = deja;
            }
        }
        drop(f);
        std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
        Ok(())
    })();
    let etat = match r {
        Ok(()) => {
            crate::systeme::notifier("Téléchargement terminé", &dest.file_name().unwrap_or_default().to_string_lossy());
            EtatDl::Fini
        }
        Err(e) if e == "pause" => EtatDl::Pause,
        Err(e) => EtatDl::Erreur(e),
    };
    avec(&l, id, |d| {
        d.vitesse = 0.0;
        d.etat = etat;
    });
    sauver(&l.lock().unwrap());
}

pub struct Telechargements {
    l: Liste,
    arrets: Arc<Mutex<HashMap<u64, Arc<AtomicBool>>>>,
    url: String,
    simultanes: Arc<Mutex<usize>>,
}

impl Telechargements {
    pub fn new() -> Self {
        let mut v: Vec<Dl> = charger("telechargements");
        for (k, d) in v.iter_mut().enumerate() {
            d.id = k as u64 + 1;
            if d.etat == EtatDl::EnCours {
                d.etat = EtatDl::Attente; // reprise au démarrage
            }
        }
        let l: Liste = Arc::new(Mutex::new(v));
        let arrets: Arc<Mutex<HashMap<u64, Arc<AtomicBool>>>> = Arc::default();
        let simultanes = Arc::new(Mutex::new(3usize));
        let (l2, a2, s2) = (l.clone(), arrets.clone(), simultanes.clone());
        std::thread::spawn(move || loop {
            {
                let mut ll = l2.lock().unwrap();
                let actifs = ll.iter().filter(|d| d.etat == EtatDl::EnCours).count();
                if actifs < *s2.lock().unwrap() {
                    if let Some(i) = ll.iter().position(|d| d.etat == EtatDl::Attente) {
                        ll[i].etat = EtatDl::EnCours;
                        let id = ll[i].id;
                        let a = Arc::new(AtomicBool::new(false));
                        a2.lock().unwrap().insert(id, a.clone());
                        let l3 = l2.clone();
                        std::thread::spawn(move || telecharger(l3, id, a));
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        });
        Telechargements { l, arrets, url: String::new(), simultanes }
    }

    fn ajouter(&mut self, url: &str) {
        let url = url.trim().to_string();
        if !url.starts_with("http") {
            return;
        }
        let l = self.l.clone();
        // en fond : une requête HEAD donne le vrai nom quand le serveur l'indique
        std::thread::spawn(move || {
            let disp = ureq::AgentBuilder::new().timeout(Duration::from_secs(8)).build().head(&url).call().ok().and_then(|r| r.header("Content-Disposition").map(String::from));
            let mut l = l.lock().unwrap();
            let dest = libre(telechargements().join(nom_fichier(&url, disp.as_deref())));
            let id = l.iter().map(|d| d.id).max().unwrap_or(0) + 1;
            l.push(Dl { id, url, dest, total: 0, recu: 0, etat: EtatDl::Attente, vitesse: 0.0 });
            sauver(&l);
        });
    }
}

impl Outil for Telechargements {
    fn nom(&self) -> &'static str {
        "⏬ Gestionnaire de téléchargements"
    }
    fn cat(&self) -> Cat {
        Cat::Fichiers
    }
    fn resume(&self) -> Option<String> {
        let n = self.l.lock().unwrap().iter().filter(|d| d.etat == EtatDl::EnCours).count();
        (n > 0).then(|| format!("⏬ {n} téléchargement(s) en cours"))
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Gestionnaire de téléchargements");
        ui.weak("Colle un lien direct vers un fichier : téléchargement en pause / reprise, même après avoir fermé Outils ou perdu la connexion.");
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.url).hint_text("https://…").desired_width(ui.available_width().min(420.0)));
            let entree = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("⬇ Télécharger").clicked() || entree {
                let u = std::mem::take(&mut self.url);
                for x in u.split_whitespace() {
                    self.ajouter(x);
                }
            }
            #[cfg(windows)]
            if ui.button("📋 Depuis le presse-papiers").clicked() {
                if let Some(t) = crate::tradinstant::win::lire_presse_papiers() {
                    for x in t.split_whitespace().filter(|x| x.starts_with("http")) {
                        self.ajouter(x);
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("En même temps :");
            let mut s = *self.simultanes.lock().unwrap();
            if ui.add(egui::DragValue::new(&mut s).range(1..=8)).changed() {
                *self.simultanes.lock().unwrap() = s;
            }
            if ui.button("📁 Ouvrir Téléchargements").clicked() {
                ouvrir(&telechargements());
            }
        });
        ui.separator();
        let mut ll = self.l.lock().unwrap();
        let mut retirer = None;
        let mut changer = false;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for d in ll.iter_mut().rev() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(d.dest.file_name().unwrap_or_default().to_string_lossy());
                        ui.weak(d.url.chars().take(70).collect::<String>());
                    });
                    let f = if d.total > 0 { d.recu as f32 / d.total as f32 } else { 0.0 };
                    ui.horizontal_wrapped(|ui| {
                        let txt = match &d.etat {
                            EtatDl::Attente => "en attente".to_string(),
                            EtatDl::EnCours => format!("{} / {} · {}/s", taille(d.recu), if d.total > 0 { taille(d.total) } else { "?".into() }, taille(d.vitesse as u64)),
                            EtatDl::Pause => format!("en pause · {}", taille(d.recu)),
                            EtatDl::Fini => format!("✔ terminé · {}", taille(d.recu)),
                            EtatDl::Erreur(e) => format!("✖ {e}"),
                        };
                        ui.add(egui::ProgressBar::new(if d.etat == EtatDl::Fini { 1.0 } else { f }).desired_width(260.0).text(txt));
                        match d.etat {
                            EtatDl::EnCours => {
                                if ui.small_button("⏸").clicked() {
                                    if let Some(a) = self.arrets.lock().unwrap().get(&d.id) {
                                        a.store(true, Relaxed);
                                    }
                                }
                            }
                            EtatDl::Pause | EtatDl::Erreur(_) => {
                                if ui.small_button("▶").clicked() {
                                    d.etat = EtatDl::Attente;
                                    changer = true;
                                }
                            }
                            EtatDl::Fini => {
                                if ui.small_button("📂").clicked() {
                                    ouvrir(&d.dest);
                                }
                            }
                            EtatDl::Attente => {}
                        }
                        if d.etat != EtatDl::EnCours && ui.small_button("✖").on_hover_text("Retirer de la liste").clicked() {
                            retirer = Some(d.id);
                        }
                    });
                });
            }
        });
        if let Some(id) = retirer {
            if let Some(d) = ll.iter().find(|d| d.id == id) {
                if d.etat != EtatDl::Fini {
                    let _ = std::fs::remove_file(format!("{}.part", d.dest.display()));
                }
            }
            ll.retain(|d| d.id != id);
            changer = true;
        }
        if changer {
            sauver(&ll);
        }
        if ll.iter().any(|d| d.etat == EtatDl::EnCours || d.etat == EtatDl::Attente) {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms() {
        assert_eq!(nom_fichier("https://ex.com/a/b/Mon%20Fichier.zip?x=1", None), "Mon Fichier.zip");
        assert_eq!(nom_fichier("https://ex.com/dl?id=3", Some("attachment; filename=\"vrai.exe\"")), "vrai.exe");
        assert_eq!(nom_fichier("https://ex.com/", None), "telechargement");
        assert_eq!(nom_fichier("https://ex.com/x", Some("attachment; filename*=UTF-8''caf%C3%A9.txt")), "café.txt");
    }
}
