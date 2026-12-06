//! 🚀 Optimiseur : état du téléphone (stockage, mémoire, batterie), ménage des fichiers inutiles,
//! blocage des traqueurs (DNS privé), applis jamais utilisées et raccourcis vers les bons réglages.
//! Sans « root », Android interdit de vider le cache des autres applis ou de les fermer : Outils fait
//! le ménage qu'il a le droit de faire et ouvre les réglages pour le reste.
use crate::android;
use crate::commun::*;
use crate::outil::{Cat, Outil};
use eframe::egui::{self, RichText};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// (titre, explication, coché au départ)
const GROUPES: [(&str, &str, bool); 6] = [
    ("🖼 Miniatures des photos", "Petites copies des photos (.thumbnails) : Android les refait tout seul.", true),
    ("🗒 Fichiers temporaires et journaux", ".tmp, .temp, .log laissés par des applis.", true),
    ("📦 Installateurs d'applis (.apk)", "Déjà installés : ils vont dans la corbeille d'Outils.", true),
    ("📥 Vieux téléchargements (plus de 3 mois)", "Regarde avant ! Ils vont dans la corbeille d'Outils.", false),
    ("📁 Dossiers vides", "", true),
    ("🗑 Corbeille d'Outils", "Supprimés pour de bon.", false),
];

type Trouves = [Vec<(PathBuf, u64)>; 6];

/// Range les fichiers inutiles du stockage dans les 6 groupes ci-dessus.
pub fn chercher(racine: &Path, corbeille: &Path, maintenant: u64) -> Trouves {
    fn parcourir(d: &Path, prof: usize, miniatures: bool, telechargements: bool, ctx: &mut (Trouves, u64, &Path)) {
        let Ok(it) = std::fs::read_dir(d) else { return };
        let mut vide = true;
        for e in it.flatten() {
            vide = false;
            let p = e.path();
            let nom = e.file_name().to_string_lossy().to_lowercase();
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                // Android/data et obb sont interdits ; la corbeille est comptée à part
                if prof < 12 && p != ctx.2 && !(prof == 1 && (nom == "data" || nom == "obb") && d.ends_with("Android")) {
                    parcourir(&p, prof + 1, miniatures || nom == ".thumbnails", telechargements || (prof == 0 && nom == "download"), ctx);
                }
                continue;
            }
            let ext = nom.rsplit_once('.').map(|x| x.1).unwrap_or("");
            let date = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|t| t.as_secs()).unwrap_or(u64::MAX);
            let g = if miniatures {
                0
            } else if matches!(ext, "tmp" | "temp" | "log") {
                1
            } else if ext == "apk" {
                2
            } else if telechargements && date < ctx.1.saturating_sub(90 * 86_400) {
                3
            } else {
                continue;
            };
            ctx.0[g].push((p, m.len()));
        }
        // les dossiers du premier niveau (DCIM, Music…) sont gardés même vides
        if vide && prof >= 2 {
            ctx.0[4].push((d.to_path_buf(), 0));
        }
    }
    let mut ctx: (Trouves, u64, &Path) = (Default::default(), maintenant, corbeille);
    parcourir(racine, 0, false, false, &mut ctx);
    ctx.0[5] = std::fs::read_dir(corbeille).into_iter().flatten().flatten().filter_map(|e| Some((e.path(), e.metadata().ok()?.len()))).collect();
    ctx.0
}

/// (libre, total) en octets du disque qui contient `p`.
fn espace(p: &str) -> Option<(u64, u64)> {
    #[cfg(unix)]
    {
        let c = std::ffi::CString::new(p).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
            return None;
        }
        return Some((s.f_bavail as u64 * s.f_frsize as u64, s.f_blocks as u64 * s.f_frsize as u64));
    }
    #[allow(unreachable_code)]
    {
        let _ = p;
        None
    }
}

/// (disponible, totale) en octets d'après /proc/meminfo.
pub fn memoire(texte: &str) -> Option<(u64, u64)> {
    let val = |cle: &str| texte.lines().find(|l| l.starts_with(cle)).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok()).map(|k| k * 1024);
    Some((val("MemAvailable:")?, val("MemTotal:")?))
}

/// Domaines de régies de pub et de traqueurs, pour vérifier qu'ils sont bloqués.
const TRAQUEURS: [&str; 6] = ["doubleclick.net", "google-analytics.com", "app-measurement.com", "adservice.google.com", "an.facebook.com", "analytics.tiktok.com"];
const BLOQUEUR: &str = "dns.adguard-dns.com";

/// Un nom est bloqué s'il ne donne aucune adresse, ou seulement 0.0.0.0 / 127.0.0.1.
fn bloque(nom: &str) -> bool {
    use std::net::ToSocketAddrs;
    match (nom, 443).to_socket_addrs() {
        Ok(v) => v.into_iter().all(|a| a.ip().is_unspecified() || a.ip().is_loopback()),
        Err(_) => true,
    }
}

fn barre(ui: &mut egui::Ui, titre: &str, libre: u64, total: u64) {
    let part = if total > 0 { libre as f32 / total as f32 } else { 1.0 };
    let c = if part < 0.10 { ROUGE } else if part < 0.20 { ORANGE } else { VERT };
    ui.label(RichText::new(format!("{titre} : {} libres sur {}", taille(libre), taille(total))).strong());
    ui.add(egui::ProgressBar::new(1.0 - part).fill(c));
}

fn reglage(ui: &mut egui::Ui, texte: &str, action: &str) {
    if ui.add(egui::Button::new(texte).wrap()).clicked() {
        android::ouvrir_reglage(action, false);
    }
}

pub struct Optimiseur {
    onglet: usize,
    vu: Instant,
    infos: (Option<(u64, u64)>, Option<(u64, u64)>, Option<android::Batterie>, Option<String>),
    trouves: Arc<Mutex<Option<Trouves>>>,
    coches: [bool; 6],
    e: Etat,
    test: Etat,
    endormies: Arc<Mutex<Option<Vec<(String, String)>>>>,
}

impl Optimiseur {
    pub fn new() -> Self {
        Optimiseur {
            onglet: 0,
            vu: Instant::now() - Duration::from_secs(9),
            infos: (None, None, None, None),
            trouves: Arc::default(),
            coches: GROUPES.map(|g| g.2),
            e: Arc::default(),
            test: Arc::default(),
            endormies: Arc::default(),
        }
    }

    fn etat(&mut self, ui: &mut egui::Ui) {
        let (disque, ram, batt, _) = self.infos.clone();
        if let Some((l, t)) = disque {
            barre(ui, "💾 Stockage", l, t);
            if (l as f32) < t as f32 * 0.10 {
                ui.colored_label(ROUGE, "Presque plein : le téléphone ralentit. Fais le ménage (onglet « Nettoyer »).");
            }
        }
        if let Some((l, t)) = ram {
            barre(ui, "🧠 Mémoire", l, t);
        }
        if let Some(b) = batt {
            ui.label(RichText::new(format!("🔋 Batterie : {} % · {:.0} °C · santé {}", b.niveau, b.temperature, b.sante)).strong());
            if b.temperature >= 40.0 {
                ui.colored_label(ORANGE, "Téléphone chaud : il se bride tout seul. Enlève la coque, arrête les jeux un moment.");
            }
        }
        ui.separator();
        ui.label(RichText::new("Pour aller plus vite").strong());
        reglage(ui, "⚡ Animations 2 fois plus rapides", "android.settings.APPLICATION_DEVELOPMENT_SETTINGS");
        ui.weak("Mets « Échelle animation fenêtres », « transitions » et « durée animation » sur 0,5x. Si l'écran ne s'ouvre pas : Réglages › À propos du téléphone › touche 7 fois « Numéro de build ».");
        reglage(ui, "💾 Stockage d'Android (gros fichiers, applis)", "android.settings.INTERNAL_STORAGE_SETTINGS");
        reglage(ui, "📱 Vider le cache d'une appli", "android.settings.MANAGE_APPLICATIONS_SETTINGS");
        ui.weak("Choisis l'appli › Stockage › Vider le cache (Outils n'a pas le droit de le faire à ta place).");
        reglage(ui, "🔋 Économiseur de batterie", "android.settings.BATTERY_SAVER_SETTINGS");
        ui.separator();
        ui.weak("Pas besoin de « tuer » les applis ouvertes : Android le fait lui-même quand la mémoire manque, et les relancer use plus de batterie.");
    }

    fn nettoyer(&mut self, ui: &mut egui::Ui) {
        if !acces_fichiers_ui(ui) {
            return;
        }
        let occupe = etat_ui(ui, &self.e);
        let trouves = self.trouves.lock().unwrap().clone();
        let Some(t) = trouves else {
            if !occupe && gros_bouton(ui, "🔍 Chercher les fichiers inutiles") {
                let r = self.trouves.clone();
                en_fond(&self.e, "Je fouille le stockage…", move || {
                    let v = chercher(Path::new(android::STOCKAGE), &corbeille(), maintenant());
                    let n: usize = v.iter().map(|g| g.len()).sum();
                    *r.lock().unwrap() = Some(v);
                    Ok(format!("{n} élément(s) trouvé(s)"))
                });
            }
            return;
        };
        let mut total = 0;
        for (k, (titre, aide, _)) in GROUPES.iter().enumerate() {
            let o: u64 = t[k].iter().map(|x| x.1).sum();
            if self.coches[k] {
                total += o;
            }
            ui.add_enabled(!t[k].is_empty(), egui::Checkbox::new(&mut self.coches[k], format!("{titre} : {} · {}", t[k].len(), taille(o))));
            if !aide.is_empty() {
                ui.weak(*aide);
            }
            if !t[k].is_empty() {
                egui::CollapsingHeader::new("voir").id_salt(k).show(ui, |ui| {
                    for (p, _) in t[k].iter().take(100) {
                        ui.small(p.display().to_string().replace(android::STOCKAGE, ""));
                    }
                });
            }
        }
        if !occupe && gros_bouton(ui, &format!("🧹 Nettoyer ({})", taille(total))) {
            let (coches, r) = (self.coches, self.trouves.clone());
            en_fond(&self.e, "Je nettoie…", move || {
                let (mut libere, mut corb) = (0u64, 0usize);
                for (k, g) in t.iter().enumerate().filter(|(k, _)| coches[*k]) {
                    for (p, o) in g {
                        let ok = match k {
                            2 | 3 => mettre_a_la_corbeille(p).is_ok(),
                            4 => std::fs::remove_dir(p).is_ok(),
                            _ => std::fs::remove_file(p).is_ok(),
                        };
                        if ok && matches!(k, 2 | 3) {
                            corb += 1;
                        } else if ok {
                            libere += o;
                        }
                    }
                }
                *r.lock().unwrap() = None;
                Ok(format!("✔ {} libérés{}", taille(libere), if corb > 0 { format!(", {corb} fichier(s) dans la corbeille d'Outils (vidée après 30 jours)") } else { String::new() }))
            });
        }
    }

    fn traqueurs(&mut self, ui: &mut egui::Ui) {
        match &self.infos.3 {
            Some(h) => ui.colored_label(VERT, format!("🛡 DNS privé actif : {h}")),
            None => ui.colored_label(ORANGE, "Aucun bloqueur : applis et sites envoient librement tes infos aux régies de pub."),
        };
        ui.label("Le plus efficace sans rien installer : le « DNS privé » d'Android. Il bloque les pubs et les traqueurs dans toutes les applis et dans Chrome.");
        if gros_bouton(ui, "🛡 Activer le bloqueur") {
            android::presse_ecrire(BLOQUEUR);
            android::ouvrir_reglage("android.settings.WIRELESS_SETTINGS", false);
        }
        ui.weak(format!("L'adresse {BLOQUEUR} (AdGuard, gratuit) est copiée. Dans l'écran qui s'ouvre : DNS privé › « Nom d'hôte du fournisseur » › colle › Enregistrer. Sur Samsung : Connexions › Plus de paramètres › DNS privé."));
        if !etat_ui(ui, &self.test) && ui.button("🔍 Tester le blocage").clicked() {
            en_fond(&self.test, "Je teste…", || {
                if bloque("wikipedia.org") {
                    return Err("Pas d'internet : impossible de tester.".into());
                }
                let n = TRAQUEURS.iter().filter(|d| bloque(d)).count();
                Ok(if n == TRAQUEURS.len() { format!("✔ {n} traqueurs sur {n} bloqués") } else { format!("⚠ {n} traqueurs bloqués sur {} : le bloqueur n'est pas actif", TRAQUEURS.len()) })
            });
        }
        ui.separator();
        reglage(ui, "🆔 Supprimer mon identifiant publicitaire", "com.google.android.gms.settings.ADS_PRIVACY");
        ui.weak("Ce numéro sert aux applis à te reconnaître d'une appli à l'autre. Une fois supprimé, elles ne peuvent plus relier ce que tu fais.");
        if ui.button("🛡 Voir quelles applis ont accès au micro, à la position…").clicked() {
            *crate::outil::OUVRIR.lock().unwrap() = Some("🛡 Permissions des applis".into());
        }
        ui.separator();
        ui.weak("Limites : les pubs de YouTube, Facebook ou Instagram ne sont pas bloquées (elles viennent des mêmes adresses que les vidéos). Si une appli ou un site ne marche plus, remets le DNS privé sur « Automatique ».");
    }

    fn applis(&mut self, ui: &mut egui::Ui) {
        if !android::acces_statistiques() {
            ui.label("Pour savoir quelles applis tu n'utilises jamais, Outils doit voir le temps passé sur chacune.");
            reglage(ui, "📊 Autoriser l'accès à l'utilisation", "android.settings.USAGE_ACCESS_SETTINGS");
            ui.weak("Trouve Outils dans la liste et active-le, puis reviens avec ←.");
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            return;
        }
        let liste = self.endormies.lock().unwrap().clone();
        let Some(v) = liste else {
            if !etat_ui(ui, &self.e) && gros_bouton(ui, "🔍 Chercher les applis endormies") {
                let r = self.endormies.clone();
                en_fond(&self.e, "Je regarde tes applis…", move || {
                    let fin = maintenant();
                    let utilisees: Vec<String> = android::temps_par_appli(fin - 30 * 86_400, fin).into_iter().map(|x| x.0).collect();
                    let mut v: Vec<(String, String)> = android::applis().into_iter().filter(|a| !a.systeme && a.paquet != "fr.poiscail.outils" && a.installee + 30 * 86_400 < fin && !utilisees.contains(&a.nom)).map(|a| (a.nom, a.paquet)).collect();
                    v.sort();
                    let n = v.len();
                    *r.lock().unwrap() = Some(v);
                    Ok(format!("{n} appli(s) pas ouverte(s) depuis 30 jours"))
                });
            }
            return;
        };
        etat_ui(ui, &self.e);
        ui.weak("Une appli qui dort prend de la place et peut tourner en cachette (notifications, position). Désinstalle celles qui ne servent plus.");
        for (nom, paquet) in &v {
            ui.horizontal_wrapped(|ui| {
                ui.strong(nom);
                if ui.small_button("🗑 Désinstaller").clicked() {
                    android::desinstaller(paquet);
                }
                if ui.small_button("⚙ Fiche").clicked() {
                    android::fiche_appli(paquet);
                }
            });
        }
        if ui.button("🔄 Recommencer").clicked() {
            *self.endormies.lock().unwrap() = None;
        }
    }
}

impl Outil for Optimiseur {
    fn nom(&self) -> &'static str {
        "🚀 Optimiseur"
    }
    fn cat(&self) -> Cat {
        Cat::Systeme
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.vu.elapsed() > Duration::from_secs(3) {
            self.vu = Instant::now();
            let disque = espace(if Path::new(android::STOCKAGE).exists() { android::STOCKAGE } else { "/" });
            let ram = std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| memoire(&t));
            self.infos = (disque, ram, android::batterie(), android::dns_prive());
        }
        ui.ctx().request_repaint_after(Duration::from_secs(3));
        onglets(ui, &mut self.onglet, &["📊 État", "🧹 Nettoyer", "🛡 Traqueurs", "💤 Applis"]);
        match self.onglet {
            0 => self.etat(ui),
            1 => self.nettoyer(ui),
            2 => self.traqueurs(ui),
            _ => self.applis(ui),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_les_fichiers_inutiles() {
        let r = std::env::temp_dir().join(format!("optim_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        let corb = r.join(".Outils-corbeille");
        for d in ["DCIM/.thumbnails", "Download", "Musique", "Documents/vide/rien", "Android/data/x"] {
            std::fs::create_dir_all(r.join(d)).unwrap();
        }
        std::fs::create_dir_all(&corb).unwrap();
        for (f, n) in [("DCIM/.thumbnails/a.jpg", 10), ("Download/jeu.apk", 20), ("Download/note.log", 5), ("Musique/chanson.mp3", 99), ("Android/data/x/c.tmp", 1), (".Outils-corbeille/1__z.txt", 3)] {
            std::fs::write(r.join(f), vec![0u8; n]).unwrap();
        }
        // « maintenant » dans 1 an : tout Download est vieux
        let t = chercher(&r, &corb, maintenant() + 365 * 86_400);
        let noms = |g: usize| t[g].iter().map(|x| x.0.file_name().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>();
        assert_eq!(noms(0), ["a.jpg"]);
        assert_eq!(noms(1), ["note.log"]);
        assert_eq!(noms(2), ["jeu.apk"]);
        assert!(t[3].is_empty());
        assert_eq!(noms(4), ["rien"]);
        assert_eq!(noms(5), ["1__z.txt"]);
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn lit_la_memoire() {
        assert_eq!(memoire("MemTotal:  8000 kB\nMemFree: 1 kB\nMemAvailable:  2000 kB\n"), Some((2000 * 1024, 8000 * 1024)));
    }
}
