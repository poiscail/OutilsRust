//! 🚀 Optimiseur : note de santé et « Tout optimiser », état du téléphone (stockage, mémoire, batterie,
//! correctif de sécurité), ménage des fichiers inutiles et des médias des messageries, bouclier
//! anti-traqueurs appli par appli (Bouclier.java) ou DNS privé, traqueurs cachés dans les applis,
//! applis endormies, lancées au démarrage ou gourmandes en données en cachette.
//! Sans « root », Android interdit de vider le cache des autres applis ou de les fermer : Outils fait
//! le ménage qu'il a le droit de faire et ouvre les réglages pour le reste.
use crate::android;
use crate::commun::*;
use crate::outil::{Cat, Outil};
use crate::optimiseur_secu as secu;
use crate::traqueurs_tel;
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
/// Ménage sans danger (« Tout optimiser ») : miniatures, temporaires, dossiers vides.
const SANS_DANGER: [bool; 6] = [true, true, false, false, true, false];

/// (messagerie, dossiers de ses médias dans le stockage)
const MESSAGERIES: [(&str, &[&str]); 4] = [
    ("WhatsApp", &["Android/media/com.whatsapp/WhatsApp/Media", "WhatsApp/Media"]),
    ("WhatsApp Business", &["Android/media/com.whatsapp.w4b/WhatsApp Business/Media", "WhatsApp Business/Media"]),
    ("Telegram", &["Android/media/org.telegram.messenger/Telegram", "Telegram"]),
    ("Snapchat", &["Snapchat"]),
];

type Liste = Vec<(PathBuf, u64)>;
type Trouves = [Liste; 6];

#[derive(Clone, Default)]
pub struct Menage {
    groupes: Trouves,
    /// (messagerie, taille totale, médias de plus de 6 mois)
    messageries: Vec<(&'static str, u64, Liste)>,
}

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

/// Taille des médias de chaque messagerie, et ceux de plus de 6 mois.
pub fn messageries(racine: &Path, maintenant: u64) -> Vec<(&'static str, u64, Liste)> {
    fn parcourir(d: &Path, limite: u64, total: &mut u64, vieux: &mut Liste) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                parcourir(&e.path(), limite, total, vieux);
            } else if e.file_name() != ".nomedia" {
                *total += m.len();
                if date_fichier(&e.path()) < limite {
                    vieux.push((e.path(), m.len()));
                }
            }
        }
    }
    let limite = maintenant.saturating_sub(180 * 86_400);
    MESSAGERIES
        .iter()
        .filter_map(|(nom, dossiers)| {
            let (mut total, mut vieux) = (0, vec![]);
            for d in dossiers.iter() {
                parcourir(&racine.join(d), limite, &mut total, &mut vieux);
            }
            (total > 0).then_some((*nom, total, vieux))
        })
        .collect()
}

/// Supprime (ou met à la corbeille d'Outils) les groupes cochés : (octets libérés, fichiers à la corbeille).
fn faire_menage(t: &Trouves, coches: [bool; 6]) -> (u64, usize) {
    let (mut libere, mut corb) = (0, 0);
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
    (libere, corb)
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

/// Âge en jours d'un correctif de sécurité « 2026-10-01 ».
pub fn age_correctif(date: &str, maintenant: u64) -> Option<i64> {
    let mut x = date.split('-').map(|n| n.parse::<u32>().ok());
    let (a, m, j) = (x.next()??, x.next()??, x.next()??);
    Some(maintenant as i64 / 86_400 - crate::quotidien2::jours_depuis_1970(a as i32, m, j))
}

#[derive(Clone, Default)]
struct Infos {
    disque: Option<(u64, u64)>,
    ram: Option<(u64, u64)>,
    batt: Option<android::Batterie>,
    dns: Option<String>,
    bouclier: bool,
    correctif: Option<String>,
}

impl Infos {
    /// Note sur 100 et ce qui fait perdre des points.
    fn note(&self) -> (i32, Vec<String>) {
        let mut v = vec![];
        let mut retirer = |n: i32, t: String| v.push((n, t));
        if let Some((l, t)) = self.disque {
            let part = l as f32 / t.max(1) as f32;
            if part < 0.10 {
                retirer(30, "Stockage presque plein".into());
            } else if part < 0.20 {
                retirer(15, "Stockage bientôt plein".into());
            }
        }
        if !self.bouclier && self.dns.is_none() {
            retirer(20, "Traqueurs pas bloqués".into());
        }
        if let Some(j) = self.correctif.as_deref().and_then(|d| age_correctif(d, maintenant())) {
            if j > 180 {
                retirer(25, format!("Correctif de sécurité vieux de {} mois", j / 30));
            } else if j > 90 {
                retirer(15, format!("Correctif de sécurité vieux de {} mois", j / 30));
            }
        }
        if let Some((l, t)) = self.ram {
            if (l as f32) < t as f32 * 0.15 {
                retirer(10, "Mémoire presque pleine".into());
            }
        }
        if self.batt.as_ref().is_some_and(|b| b.temperature >= 40.0) {
            retirer(10, "Téléphone chaud".into());
        }
        (100 - v.iter().map(|x| x.0).sum::<i32>(), v.into_iter().map(|x| format!("−{} : {}", x.0, x.1)).collect())
    }
}

/// Fichier d'échange avec le bouclier (dossier privé d'Outils).
fn fichier(nom: &str) -> PathBuf {
    crate::outil::chemin("x").with_file_name(nom)
}

/// Un nom est bloqué s'il ne donne aucune adresse, ou seulement 0.0.0.0 / 127.0.0.1.
fn bloque(nom: &str) -> bool {
    use std::net::ToSocketAddrs;
    match (nom, 443).to_socket_addrs() {
        Ok(v) => v.into_iter().all(|a| a.ip().is_unspecified() || a.ip().is_loopback()),
        Err(_) => true,
    }
}

const BLOQUEUR: &str = "dns.adguard-dns.com";
const TESTS: [&str; 6] = ["doubleclick.net", "google-analytics.com", "app-measurement.com", "adservice.google.com", "an.facebook.com", "analytics.tiktok.com"];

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

/// Résultat de l'analyse des applis.
#[derive(Clone, Default)]
struct Applis {
    /// (nom, paquet)
    endormies: Vec<(String, String)>,
    demarrage: Vec<(String, String)>,
    /// (nom, octets en arrière-plan sur les données mobiles)
    en_fond: Vec<(String, u64)>,
    /// exemptées de l'économie de batterie (tournent sans arrêt)
    sans_economie: Vec<(String, String)>,
}

pub struct Optimiseur {
    onglet: usize,
    vu: Instant,
    infos: Infos,
    menage: Arc<Mutex<Option<Menage>>>,
    coches: [bool; 6],
    coches_msg: Vec<bool>,
    e: Etat,
    test: Etat,
    applis: Arc<Mutex<Option<Applis>>>,
    /// (appli, traqueurs trouvés), et (fait, total) pendant la recherche
    traqueurs: Arc<Mutex<(Vec<(String, Vec<&'static str>)>, usize, usize)>>,
    /// applis non protégées par le bouclier ; liste des applis pour les choisir
    exclues: Vec<String>,
    toutes: Arc<Mutex<Option<Vec<(String, String)>>>>,
    bloques: Vec<(String, u64)>,
    bilan: Arc<Mutex<Option<secu::Bilan>>>,
    e_secu: Etat,
    notifs: secu::Notifs,
    pouvoirs: crate::superpouvoirs_tel::SuperPouvoirs,
    reglages: std::collections::HashMap<String, String>,
}

impl Optimiseur {
    pub fn new() -> Self {
        let exclues = std::fs::read_to_string(fichier("bouclier_exclues.txt")).unwrap_or_default().lines().map(String::from).collect();
        Optimiseur {
            onglet: 0,
            vu: Instant::now() - Duration::from_secs(9),
            infos: Infos::default(),
            menage: Arc::default(),
            coches: GROUPES.map(|g| g.2),
            coches_msg: vec![],
            e: Arc::default(),
            test: Arc::default(),
            applis: Arc::default(),
            traqueurs: Arc::default(),
            exclues,
            toutes: Arc::default(),
            bloques: vec![],
            bilan: Arc::default(),
            e_secu: Arc::default(),
            notifs: Default::default(),
            pouvoirs: Default::default(),
            reglages: Default::default(),
        }
    }

    fn rafraichir(&mut self) {
        self.infos = Infos {
            disque: espace(if Path::new(android::STOCKAGE).exists() { android::STOCKAGE } else { "/" }),
            ram: std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| memoire(&t)),
            batt: android::batterie(),
            dns: android::dns_prive(),
            bouclier: android::bouclier_actif(),
            correctif: android::correctif_securite(),
        };
        let mut b: Vec<(String, u64)> = std::fs::read_to_string(fichier("bouclier_bloques.txt")).unwrap_or_default().lines().filter_map(|l| l.split_once('\t').and_then(|(d, n)| Some((d.to_string(), n.parse().ok()?)))).collect();
        b.sort_by_key(|x| std::cmp::Reverse(x.1));
        self.bloques = b;
        self.reglages = secu::cles(&android::java_texte("Securite", "reglages"));
    }

    fn etat(&mut self, ui: &mut egui::Ui) {
        let i = self.infos.clone();
        let (note, raisons) = i.note();
        let c = if note >= 80 { VERT } else if note >= 50 { ORANGE } else { ROUGE };
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(format!("{note}/100")).size(54.0).strong().color(c));
            ui.label(if note >= 80 { "Ton téléphone est en forme" } else if note >= 50 { "Peut mieux faire" } else { "Ton téléphone a besoin d'aide" });
        });
        for r in &raisons {
            ui.colored_label(ORANGE, r);
        }
        if !etat_ui(ui, &self.e) && gros_bouton(ui, "✨ Tout optimiser") {
            en_fond(&self.e, "J'optimise…", || {
                let t = chercher(Path::new(android::STOCKAGE), &corbeille(), maintenant());
                let (libere, _) = faire_menage(&t, SANS_DANGER);
                android::presse_vider();
                Ok(format!("✔ {} libérés, presse-papiers vidé. Pour la suite : onglets Traqueurs et Applis.", taille(libere)))
            });
        }
        ui.weak("Fait le ménage sans danger (miniatures, fichiers temporaires, dossiers vides) et vide le presse-papiers. Il faut l'accès aux fichiers (onglet Nettoyer).");
        ui.separator();
        if let Some((l, t)) = i.disque {
            barre(ui, "💾 Stockage", l, t);
        }
        if let Some((l, t)) = i.ram {
            barre(ui, "🧠 Mémoire", l, t);
        }
        if let Some(b) = &i.batt {
            ui.label(RichText::new(format!("🔋 Batterie : {} % · {:.0} °C · santé {}", b.niveau, b.temperature, b.sante)).strong());
            if b.temperature >= 40.0 {
                ui.colored_label(ORANGE, "Téléphone chaud : il se bride tout seul. Enlève la coque, arrête les jeux un moment.");
            }
        }
        if let Some(d) = &i.correctif {
            let age = age_correctif(d, maintenant()).unwrap_or(0);
            ui.label(RichText::new(format!("🔐 Correctif de sécurité du {d} (il y a {} mois)", age / 30)).strong());
            if age > 90 {
                ui.colored_label(ORANGE, "Plus de 3 mois : des failles connues ne sont pas corrigées. Cherche une mise à jour (Réglages › Système › Mise à jour). S'il n'y en a plus, ton téléphone n'est plus suivi : évite les applis venues d'ailleurs que le Play Store.");
                reglage(ui, "🔄 Chercher une mise à jour", "android.settings.SYSTEM_UPDATE_SETTINGS");
            }
        }
        ui.separator();
        ui.label(RichText::new("Pour aller plus vite").strong());
        self.developpeur(ui);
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
        if ui.add(egui::Button::new("👯 Doublons et plus gros fichiers").wrap()).clicked() {
            *crate::outil::OUVRIR.lock().unwrap() = Some("📂 Fichiers du téléphone".into());
        }
        let occupe = etat_ui(ui, &self.e);
        let menage = self.menage.lock().unwrap().clone();
        let Some(m) = menage else {
            if !occupe && gros_bouton(ui, "🔍 Chercher les fichiers inutiles") {
                let r = self.menage.clone();
                en_fond(&self.e, "Je fouille le stockage…", move || {
                    let racine = Path::new(android::STOCKAGE);
                    let m = Menage { groupes: chercher(racine, &corbeille(), maintenant()), messageries: messageries(racine, maintenant()) };
                    let n: usize = m.groupes.iter().map(|g| g.len()).sum();
                    *r.lock().unwrap() = Some(m);
                    Ok(format!("{n} élément(s) trouvé(s)"))
                });
            }
            return;
        };
        self.coches_msg.resize(m.messageries.len(), false);
        let t = &m.groupes;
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
        if !m.messageries.is_empty() {
            ui.separator();
            ui.label(RichText::new("💬 Photos et vidéos reçues dans les messageries").strong());
            for (k, (nom, tot, vieux)) in m.messageries.iter().enumerate() {
                let o: u64 = vieux.iter().map(|x| x.1).sum();
                if self.coches_msg[k] {
                    total += o;
                }
                ui.label(format!("{nom} : {} en tout", taille(*tot)));
                ui.add_enabled(!vieux.is_empty(), egui::Checkbox::new(&mut self.coches_msg[k], format!("plus de 6 mois : {} fichier(s) · {}", vieux.len(), taille(o))));
            }
            ui.weak("Ils vont dans la corbeille d'Outils. Les discussions restent : seuls les médias reçus partent.");
        }
        if !occupe && gros_bouton(ui, &format!("🧹 Nettoyer ({})", taille(total))) {
            let (coches, msg, r) = (self.coches, self.coches_msg.clone(), self.menage.clone());
            en_fond(&self.e, "Je nettoie…", move || {
                let (libere, mut corb) = faire_menage(&m.groupes, coches);
                for (_, (_, _, vieux)) in m.messageries.iter().enumerate().filter(|(k, _)| msg[*k]) {
                    corb += vieux.iter().filter(|(p, _)| mettre_a_la_corbeille(p).is_ok()).count();
                }
                *r.lock().unwrap() = None;
                Ok(format!("✔ {} libérés{}", taille(libere), if corb > 0 { format!(", {corb} fichier(s) dans la corbeille d'Outils (vidée après 30 jours)") } else { String::new() }))
            });
        }
    }

    fn bouclier(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("🛡 Bouclier anti-traqueurs").strong());
        if self.infos.bouclier {
            ui.colored_label(VERT, format!("Actif : {} traqueurs bloqués", self.bloques.iter().map(|x| x.1).sum::<u64>()));
            for (d, n) in self.bloques.iter().take(5) {
                ui.small(format!("{d} : {n}"));
            }
            if ui.button("⏹ Couper le bouclier").clicked() {
                android::bouclier(false);
            }
        } else {
            ui.label("Il bloque les traqueurs dans toutes les applis, et tu choisis les applis à protéger. Android le montre comme un VPN (clé en haut de l'écran), mais rien ne sort du téléphone : seules les recherches d'adresses passent par lui.");
            if gros_bouton(ui, "🛡 Allumer le bouclier") {
                let _ = std::fs::write(fichier("bouclier_domaines.txt"), traqueurs_tel::DOMAINES.join("\n"));
                if !android::bouclier(true) {
                    *self.test.lock().unwrap() = (false, "Android demande ton accord : touche « OK », puis touche encore « Allumer le bouclier ».".into());
                }
            }
            ui.weak("Android n'accepte qu'un seul VPN : un autre VPN serait coupé. Mets aussi le DNS privé sur « Désactivé ».");
        }
        egui::CollapsingHeader::new(format!("Applis protégées ({} non protégée(s))", self.exclues.len())).id_salt("protegees").show(ui, |ui| {
            let liste = self.toutes.lock().unwrap().clone();
            let Some(v) = liste else {
                let r = self.toutes.clone();
                *r.lock().unwrap() = Some(vec![]);
                std::thread::spawn(move || {
                    let mut v: Vec<(String, String)> = android::applis().into_iter().filter(|a| !a.systeme).map(|a| (a.nom, a.paquet)).collect();
                    v.sort();
                    *r.lock().unwrap() = Some(v);
                });
                return;
            };
            ui.weak("Décoche une appli qui ne marche plus avec le bouclier.");
            let mut change = false;
            for (nom, paquet) in &v {
                let mut protegee = !self.exclues.contains(paquet);
                if ui.checkbox(&mut protegee, nom).changed() {
                    change = true;
                    if protegee { self.exclues.retain(|p| p != paquet) } else { self.exclues.push(paquet.clone()) }
                }
            }
            if change {
                let _ = std::fs::write(fichier("bouclier_exclues.txt"), self.exclues.join("\n"));
                if self.infos.bouclier {
                    android::bouclier(true); // relance avec la nouvelle liste
                }
            }
        });
    }

    fn traqueurs(&mut self, ui: &mut egui::Ui) {
        if self.infos.bouclier {
            ui.colored_label(VERT, "🛡 Bouclier actif");
        } else if let Some(h) = &self.infos.dns {
            ui.colored_label(VERT, format!("🛡 DNS privé actif : {h}"));
        } else {
            ui.colored_label(ORANGE, "Aucun bloqueur : applis et sites envoient librement tes infos aux régies de pub.");
        }
        self.bouclier(ui);
        egui::CollapsingHeader::new("Sans VPN : le DNS privé d'Android").id_salt("dns").show(ui, |ui| {
            ui.label("Il bloque aussi les traqueurs dans toutes les applis, mais pour toutes à la fois.");
            if ui.add(egui::Button::new("🛡 Copier l'adresse et ouvrir les réglages").wrap()).clicked() {
                android::presse_ecrire(BLOQUEUR);
                android::ouvrir_reglage("android.settings.WIRELESS_SETTINGS", false);
            }
            ui.weak(format!("L'adresse {BLOQUEUR} (AdGuard, gratuit) est copiée. Dans l'écran qui s'ouvre : DNS privé › « Nom d'hôte du fournisseur » › colle › Enregistrer. Sur Samsung : Connexions › Plus de paramètres › DNS privé."));
        });
        if !etat_ui(ui, &self.test) && ui.button("🔍 Tester le blocage").clicked() {
            en_fond(&self.test, "Je teste…", || {
                if bloque("wikipedia.org") {
                    return Err("Pas d'internet : impossible de tester.".into());
                }
                let n = TESTS.iter().filter(|d| bloque(d)).count();
                Ok(if n == TESTS.len() { format!("✔ {n} traqueurs sur {n} bloqués") } else { format!("⚠ {n} traqueurs bloqués sur {} : le blocage n'est pas actif", TESTS.len()) })
            });
        }
        ui.separator();
        ui.label(RichText::new("🕵 Traqueurs cachés dans tes applis").strong());
        let (liste, fait, total) = self.traqueurs.lock().unwrap().clone();
        if total > 0 && fait < total {
            ui.add(egui::ProgressBar::new(fait as f32 / total as f32).text(format!("{fait}/{total} applis")));
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        } else if ui.add(egui::Button::new(if liste.is_empty() { "🔍 Chercher les traqueurs dans mes applis" } else { "🔄 Recommencer" }).wrap()).clicked() {
            let r = self.traqueurs.clone();
            std::thread::spawn(move || {
                let applis: Vec<_> = android::applis().into_iter().filter(|a| !a.systeme).collect();
                *r.lock().unwrap() = (vec![], 0, applis.len());
                for a in applis {
                    let t = android::apk(&a.paquet).map(|p| traqueurs_tel::dans_apk(Path::new(&p))).unwrap_or_default();
                    let mut g = r.lock().unwrap();
                    g.0.push((a.nom, t));
                    g.0.sort_by(|x, y| y.1.len().cmp(&x.1.len()).then(x.0.cmp(&y.0)));
                    g.1 += 1;
                }
            });
        }
        ui.weak("Outils lit le code de chaque appli et cherche les morceaux connus de régies de pub et de mesure d'audience (comme Exodus Privacy). Un traqueur dans le code ne veut pas dire qu'il est utilisé à chaque fois.");
        for (nom, t) in &liste {
            let c = if t.len() >= 5 { ROUGE } else if t.is_empty() { VERT } else { ORANGE };
            egui::CollapsingHeader::new(RichText::new(format!("{nom} : {} traqueur(s)", t.len())).color(c)).id_salt(("traq", nom)).show(ui, |ui| {
                for x in t {
                    ui.small(*x);
                }
            });
        }
        ui.separator();
        if ui.button("📋 Vider le presse-papiers").clicked() {
            android::presse_vider();
        }
        ui.weak("Un mot de passe ou un code copié y reste longtemps, et les applis peuvent le lire.");
        reglage(ui, "🆔 Supprimer mon identifiant publicitaire", "com.google.android.gms.settings.ADS_PRIVACY");
        ui.weak("Ce numéro sert aux applis à te reconnaître d'une appli à l'autre. Une fois supprimé, elles ne peuvent plus relier ce que tu fais.");
        if ui.add(egui::Button::new("🛡 Voir quelles applis ont accès au micro, à la position…").wrap()).clicked() {
            *crate::outil::OUVRIR.lock().unwrap() = Some("🛡 Permissions des applis".into());
        }
        ui.separator();
        ui.weak("Limites : les pubs de YouTube, Facebook ou Instagram ne sont pas bloquées (elles viennent des mêmes adresses que les vidéos).");
    }

    fn applis(&mut self, ui: &mut egui::Ui) {
        if !android::acces_statistiques() {
            ui.label("Pour savoir quelles applis tu n'utilises jamais et lesquelles consomment en cachette, Outils doit voir l'utilisation de chacune.");
            reglage(ui, "📊 Autoriser l'accès à l'utilisation", "android.settings.USAGE_ACCESS_SETTINGS");
            ui.weak("Trouve Outils dans la liste et active-le, puis reviens avec ←.");
            crate::commun::restreint_ui(ui, 35);
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            return;
        }
        let liste = self.applis.lock().unwrap().clone();
        let Some(a) = liste else {
            if !etat_ui(ui, &self.e) && gros_bouton(ui, "🔍 Analyser mes applis") {
                let r = self.applis.clone();
                en_fond(&self.e, "Je regarde tes applis…", move || {
                    let fin = maintenant();
                    let debut = fin - 30 * 86_400;
                    let utilisees: Vec<String> = android::temps_par_appli(debut, fin).into_iter().map(|x| x.0).collect();
                    let mut x = Applis::default();
                    let applis: Vec<_> = android::applis().into_iter().filter(|a| !a.systeme && a.paquet != "fr.poiscail.outils").collect();
                    let noms: Vec<(String, String)> = applis.iter().map(|a| (a.nom.clone(), a.paquet.clone())).collect();
                    for a in applis {
                        if a.permissions.iter().any(|p| p == "android.permission.RECEIVE_BOOT_COMPLETED") {
                            x.demarrage.push((a.nom.clone(), a.paquet.clone()));
                        }
                        if a.installee + 30 * 86_400 < fin && !utilisees.contains(&a.nom) {
                            x.endormies.push((a.nom, a.paquet));
                        }
                    }
                    x.endormies.sort();
                    x.demarrage.sort();
                    for l in android::java_texte("Securite", "applis").lines() {
                        let v: Vec<&str> = l.split('\t').collect();
                        if v.len() == 4 && v[2] == "true" && v[0] != "fr.poiscail.outils" {
                            let nom = noms.iter().find(|a| a.1 == v[0]).map_or(v[0].to_string(), |a| a.0.clone());
                            x.sans_economie.push((nom, v[0].to_string()));
                        }
                    }
                    x.sans_economie.sort();
                    x.en_fond = android::conso_en_fond(true, debut, fin).into_iter().map(|(n, rx, tx)| (n, rx + tx)).filter(|y| y.1 > 5_000_000).take(10).collect();
                    *r.lock().unwrap() = Some(x);
                    Ok(String::new())
                });
            }
            return;
        };
        let liste_applis = secu::liste;
        egui::CollapsingHeader::new(RichText::new(format!("💤 Pas ouvertes depuis 30 jours : {}", a.endormies.len())).strong()).id_salt("dort").default_open(true).show(ui, |ui| {
            ui.weak("Elles prennent de la place et peuvent tourner en cachette (notifications, position). Désinstalle celles qui ne servent plus.");
            liste_applis(ui, &a.endormies, true);
        });
        egui::CollapsingHeader::new(RichText::new(format!("🚀 Se lancent au démarrage : {}", a.demarrage.len())).strong()).id_salt("demarre").show(ui, |ui| {
            ui.weak("Elles démarrent avec le téléphone et restent en veille. Dans la fiche : Batterie › « Restreinte » pour celles dont tu n'as pas besoin tout le temps.");
            liste_applis(ui, &a.demarrage, false);
        });
        egui::CollapsingHeader::new(RichText::new(format!("📶 Données mobiles en cachette : {}", a.en_fond.len())).strong()).id_salt("fond").show(ui, |ui| {
            ui.weak("Ce qu'elles ont envoyé ou reçu sur 30 jours quand tu ne t'en servais pas. Pour les calmer : fiche de l'appli › Données mobiles › couper « Données en arrière-plan ».");
            for (nom, o) in &a.en_fond {
                ui.label(format!("{nom} : {}", taille(*o)));
            }
            reglage(ui, "📱 Ouvrir la liste des applis", "android.settings.MANAGE_APPLICATIONS_SETTINGS");
        });
        egui::CollapsingHeader::new(RichText::new(format!("🔋 Échappent à l'économie de batterie : {}", a.sans_economie.len())).strong()).id_salt("eco").show(ui, |ui| {
            ui.weak("Elles ont le droit de tourner sans arrêt en arrière-plan. Normal pour un réveil, une montre ou une messagerie ; sinon, dans la fiche : Batterie › « Optimisée ».");
            liste_applis(ui, &a.sans_economie, false);
        });
        if ui.button("🔄 Recommencer").clicked() {
            *self.applis.lock().unwrap() = None;
        }
    }

    /// Réglages cachés des « options pour les développeurs », expliqués un par un.
    fn developpeur(&mut self, ui: &mut egui::Ui) {
        let r = &self.reglages;
        let ram_go = self.infos.ram.map_or(8, |x| x.1 >> 30);
        if r.get("dev").is_some_and(|d| d != "1") {
            ui.colored_label(ORANGE, "Les options pour les développeurs sont cachées. Pour les faire apparaître : Réglages › À propos du téléphone › touche 7 fois « Numéro de build » (sur Xiaomi : « Version de MIUI/HyperOS »).");
            reglage(ui, "ℹ À propos du téléphone", "android.settings.DEVICE_INFO_SETTINGS");
        }
        if let Some(a) = r.get("animation").and_then(|a| a.parse::<f32>().ok()) {
            ui.label(format!("Animations actuelles : {a}x{}", if a <= 0.5 { " ✔" } else { "" }));
        }
        let conseils: Vec<(&str, String)> = vec![
            ("⚡ Animations", "« Échelle animation fenêtres », « transitions » et « durée animation » sur 0,5x : tout s'ouvre 2 fois plus vite.".into()),
            ("🧊 Geler les applis en cache", "« Suspendre l'exécution des applis en cache » : Activé. Les applis en arrière-plan ne prennent plus le processeur ni la batterie.".into()),
            ("🚦 Limite d'applis en arrière-plan", if ram_go <= 4 { format!("Ton téléphone a {ram_go} Go de mémoire : « Limite de processus en arrière-plan » sur « Au plus 4 processus ». Plus fluide, mais les applis se rechargent plus souvent.") } else { format!("Ton téléphone a {ram_go} Go de mémoire : laisse « Limite standard », il n'en a pas besoin.") }),
            ("🌙 Mode sombre partout", "« Forcer le mode sombre » (ou « Ignorer l'activation forcée du mode sombre ») : Activé. Les applis sans thème sombre passent en sombre : moins de batterie sur un écran OLED, plus doux le soir.".into()),
            ("📶 Données mobiles toujours actives", "Désactivé si tu es surtout en Wi-Fi : la 4G/5G ne reste plus allumée pour rien.".into()),
            ("📡 Limitation de la recherche Wi-Fi", "Laisse-la Activée : le téléphone cherche moins souvent les Wi-Fi, ça économise la batterie.".into()),
        ];
        for (titre, texte) in conseils {
            egui::CollapsingHeader::new(titre).id_salt(titre).show(ui, |ui| {
                ui.label(texte);
            });
        }
        reglage(ui, "🛠 Ouvrir les options pour les développeurs", "android.settings.APPLICATION_DEVELOPMENT_SETTINGS");
        ui.weak("Les noms changent un peu selon la marque. En cas de souci, tout se remet comme avant en coupant les options pour les développeurs.");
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
            self.rafraichir();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(3));
        onglets(ui, &mut self.onglet, &["📊 État", "🧹 Nettoyer", "🛡 Traqueurs", "💤 Applis", "🕵 Sécurité", "🔒 Vie privée", "🔔 Notifs", "🦸 Super-pouvoirs"]);
        match self.onglet {
            0 => self.etat(ui),
            1 => self.nettoyer(ui),
            2 => self.traqueurs(ui),
            3 => self.applis(ui),
            4 | 5 => {
                if let Some(b) = secu::bilan(ui, &self.bilan, &self.e_secu) {
                    if self.onglet == 4 { secu::securite(ui, &b) } else { secu::vie_privee(ui, &b) }
                }
            }
            6 => self.notifs.ui(ui),
            _ => self.pouvoirs.ui(ui),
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
        for d in ["DCIM/.thumbnails", "Download", "Musique", "Documents/vide/rien", "Android/data/x", "WhatsApp/Media/Images"] {
            std::fs::create_dir_all(r.join(d)).unwrap();
        }
        std::fs::create_dir_all(&corb).unwrap();
        for (f, n) in [("DCIM/.thumbnails/a.jpg", 10), ("Download/jeu.apk", 20), ("Download/note.log", 5), ("Musique/chanson.mp3", 99), ("Android/data/x/c.tmp", 1), (".Outils-corbeille/1__z.txt", 3), ("WhatsApp/Media/Images/photo.jpg", 40), ("WhatsApp/Media/Images/.nomedia", 0)] {
            std::fs::write(r.join(f), vec![0u8; n]).unwrap();
        }
        // « maintenant » dans 1 an : tout est vieux
        let dans_un_an = maintenant() + 365 * 86_400;
        let t = chercher(&r, &corb, dans_un_an);
        let noms = |g: usize| t[g].iter().map(|x| x.0.file_name().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>();
        assert_eq!(noms(0), ["a.jpg"]);
        assert_eq!(noms(1), ["note.log"]);
        assert_eq!(noms(2), ["jeu.apk"]);
        assert!(t[3].is_empty());
        assert_eq!(noms(4), ["rien"]);
        assert_eq!(noms(5), ["1__z.txt"]);
        let m = messageries(&r, dans_un_an);
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].0, m[0].1, m[0].2.len()), ("WhatsApp", 40, 1));
        assert!(messageries(&r, maintenant())[0].2.is_empty());
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn lit_la_memoire() {
        assert_eq!(memoire("MemTotal:  8000 kB\nMemFree: 1 kB\nMemAvailable:  2000 kB\n"), Some((2000 * 1024, 8000 * 1024)));
    }

    #[test]
    fn age_du_correctif_et_note() {
        assert_eq!(age_correctif("1970-01-11", 20 * 86_400), Some(10));
        assert_eq!(age_correctif("pas une date", 0), None);
        let i = Infos { disque: Some((5, 100)), dns: Some("x".into()), ..Default::default() };
        assert_eq!(i.note().0, 70);
        assert_eq!(Infos { bouclier: true, ..Default::default() }.note().0, 100);
    }
}
