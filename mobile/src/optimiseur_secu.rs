//! Onglets « Sécurité », « Vie privée » et « Notifs » de l'Optimiseur : logiciels espions connus,
//! applis aux pouvoirs dangereux ou cachées, réglages de sécurité, protection avancée, position en
//! arrière-plan, applis hors Play Store, réglages des marques et du compte Google, filtre anti-pub
//! des notifications (Notifs.java). Les contrôles Android sont dans Securite.java (lecture seule).
use crate::android;
use crate::commun::*;
use eframe::egui::{self, RichText};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Liste de l'association Échap (CC BY 4.0) : « p<TAB>paquet<TAB>nom » ou « c<TAB>SHA-1<TAB>nom ».
const ESPIONS: &str = include_str!("espions.txt");

/// Nom du logiciel espion connu qui correspond à ce paquet ou à ce certificat.
pub fn espion(liste: &str, paquet: &str, sha1: &str) -> Option<String> {
    liste.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut x = l.split('\t');
        let (genre, cle, nom) = (x.next()?, x.next()?, x.next()?);
        let ok = match genre {
            "p" => cle == paquet,
            "c" => !sha1.is_empty() && cle.eq_ignore_ascii_case(sha1),
            _ => false,
        };
        ok.then(|| nom.to_string())
    })
}

/// « cle=valeur » par ligne.
pub fn cles(texte: &str) -> HashMap<String, String> {
    texte.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// Boutiques d'applis connues (le reste est « installé d'ailleurs »).
const BOUTIQUES: [&str; 8] = ["com.android.vending", "com.sec.android.app.samsungapps", "com.huawei.appmarket", "com.xiaomi.market", "com.heytap.market", "org.fdroid.fdroid", "com.amazon.venezia", "com.aurora.store"];

/// Mots qui trahissent une notification publicitaire (modifiables dans l'onglet).
pub const MOTS_PUB: &str = "promo\npromotion\nsoldes\nréduction\n-50 %\n-50%\noffre spéciale\noffre limitée\ncode promo\nbon plan\ngratuit pendant\ntu nous manques\nvous nous manquez\nne rate pas\nne manquez pas\nprofitez\nlivraison offerte\ndernière chance\nblack friday\ncashback";

#[derive(Clone, Default)]
pub struct Bilan {
    pub reglages: HashMap<String, String>,
    /// (nom, paquet, logiciel espion)
    pub espions: Vec<(String, String, String)>,
    pub admins: Vec<(String, String)>,
    pub notif: Vec<(String, String)>,
    pub ecran: Vec<(String, String)>,
    pub cachees: Vec<(String, String)>,
    pub position: Vec<(String, String)>,
    /// (nom, paquet, d'où, données envoyées et reçues en 30 jours)
    pub ailleurs: Vec<(String, String, String, u64)>,
    pub sans_economie: Vec<(String, String)>,
}

/// Contrôle complet (quelques secondes : à lancer en arrière-plan).
pub fn verifier() -> Bilan {
    let applis = android::applis();
    let nom = |p: &str| applis.iter().find(|a| a.paquet == p).map_or_else(|| p.to_string(), |a| a.nom.clone());
    let moi = |p: &str| p == "fr.poiscail.outils";
    let mut b = Bilan { reglages: cles(&android::java_texte("Securite", "reglages")), ..Default::default() };
    for p in android::java_texte("Securite", "admins").lines().filter(|p| !p.is_empty() && !moi(p)) {
        b.admins.push((nom(p), p.to_string()));
    }
    for l in android::java_texte("Securite", "lecteurs").lines() {
        if let Some((genre, p)) = l.split_once('\t').filter(|x| !moi(x.1)) {
            let v = if genre == "notif" { &mut b.notif } else { &mut b.ecran };
            if !v.iter().any(|x| x.1 == p) {
                v.push((nom(p), p.to_string()));
            }
        }
    }
    for l in android::java_texte("Securite", "applis").lines() {
        let x: Vec<&str> = l.split('\t').collect();
        let [p, cachee, sans_eco, sha] = x[..] else { continue };
        if moi(p) {
            continue;
        }
        if let Some(e) = espion(ESPIONS, p, sha) {
            b.espions.push((nom(p), p.to_string(), e));
        }
        if cachee == "true" {
            b.cachees.push((nom(p), p.to_string()));
        }
        if sans_eco == "true" {
            b.sans_economie.push((nom(p), p.to_string()));
        }
    }
    let fin = maintenant();
    let conso: Vec<(String, u64)> = [true, false].iter().flat_map(|m| android::conso_par_appli(*m, fin - 30 * 86_400, fin)).map(|(n, rx, tx)| (n, rx + tx)).collect();
    for a in applis.iter().filter(|a| !a.systeme && !moi(&a.paquet)) {
        if a.accordees.iter().any(|p| p == "android.permission.ACCESS_BACKGROUND_LOCATION") {
            b.position.push((a.nom.clone(), a.paquet.clone()));
        }
        let source = a.installateur.clone().unwrap_or_default();
        if !BOUTIQUES.contains(&source.as_str()) {
            let donnees = conso.iter().filter(|c| c.0 == a.nom).map(|c| c.1).sum();
            b.ailleurs.push((a.nom.clone(), a.paquet.clone(), if source.is_empty() { "fichier .apk".into() } else { source }, donnees));
        }
    }
    for v in [&mut b.admins, &mut b.notif, &mut b.ecran, &mut b.cachees, &mut b.position, &mut b.sans_economie] {
        v.sort();
    }
    b.ailleurs.sort_by_key(|x| std::cmp::Reverse(x.3));
    b
}

fn reglage(ui: &mut egui::Ui, texte: &str, action: &str) {
    if ui.add(egui::Button::new(texte).wrap()).clicked() {
        android::ouvrir_reglage(action, false);
    }
}

/// Liste d'applis avec « Fiche » (et « Désinstaller »).
pub fn liste(ui: &mut egui::Ui, v: &[(String, String)], effacer: bool) {
    for (nom, paquet) in v {
        ui.horizontal_wrapped(|ui| {
            ui.strong(nom);
            if effacer && ui.small_button("🗑 Désinstaller").clicked() {
                android::desinstaller(paquet);
            }
            if ui.small_button("⚙ Fiche").clicked() {
                android::fiche_appli(paquet);
            }
        });
    }
}

/// Une ligne de contrôle : ✔ en vert ou ⚠ en orange.
fn ligne(ui: &mut egui::Ui, ok: bool, bien: &str, mal: &str) {
    if ok {
        ui.colored_label(VERT, format!("✔ {bien}"));
    } else {
        ui.colored_label(ORANGE, format!("⚠ {mal}"));
    }
}

/// Lance le contrôle s'il n'est pas fait ; renvoie le bilan quand il est prêt.
pub fn bilan(ui: &mut egui::Ui, b: &Arc<Mutex<Option<Bilan>>>, e: &Etat) -> Option<Bilan> {
    let x = b.lock().unwrap().clone();
    if x.is_none() && !etat_ui(ui, e) && gros_bouton(ui, "🔍 Vérifier mon téléphone") {
        let r = b.clone();
        en_fond(e, "Je vérifie…", move || {
            *r.lock().unwrap() = Some(verifier());
            Ok(String::new())
        });
    }
    if x.is_some() && ui.button("🔄 Vérifier à nouveau").clicked() {
        *b.lock().unwrap() = None;
    }
    x
}

pub fn securite(ui: &mut egui::Ui, b: &Bilan) {
    let r = &b.reglages;
    let vrai = |k: &str| r.get(k).is_some_and(|v| v == "true" || v == "1");
    ui.label(RichText::new("🕵 Logiciels espions").strong());
    if b.espions.is_empty() {
        ui.colored_label(VERT, "✔ Aucun logiciel espion connu.");
    } else {
        for (nom, paquet, e) in &b.espions {
            ui.colored_label(ROUGE, format!("⛔ {nom} est le logiciel espion « {e} »"));
            liste(ui, &[(nom.clone(), paquet.clone())], true);
        }
        ui.weak("Quelqu'un l'a sans doute installé pour te surveiller. Avant de l'enlever, pense à ta sécurité : la personne saura que tu l'as trouvé. En France, le 3919 (gratuit) peut t'aider.");
    }
    ui.weak("Liste de l'association Échap (stalkerware-indicators, CC BY 4.0). Ne rien trouver ne prouve pas qu'il n'y a rien.");
    ui.separator();
    ui.label(RichText::new("Applis aux pouvoirs dangereux").strong());
    for (titre, v, aide, action) in [
        ("👑 Administrateurs du téléphone", &b.admins, "Ils peuvent bloquer ou effacer le téléphone.", "android.settings.SECURITY_SETTINGS"),
        ("👁 Lisent tes notifications", &b.notif, "Ils voient tes messages et tes codes reçus par SMS.", "android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS"),
        ("🖥 Lisent l'écran (accessibilité)", &b.ecran, "Ils voient tout ce qui s'affiche et ce que tu tapes.", "android.settings.ACCESSIBILITY_SETTINGS"),
        ("🙈 Applis cachées (sans icône)", &b.cachees, "Souvent normal (claviers, extensions), mais les espions se cachent comme ça.", "android.settings.MANAGE_APPLICATIONS_SETTINGS"),
    ] {
        egui::CollapsingHeader::new(RichText::new(format!("{titre} : {}", v.len())).color(if v.is_empty() { VERT } else { ORANGE })).id_salt(titre).show(ui, |ui| {
            ui.weak(aide);
            liste(ui, v, true);
            reglage(ui, "⚙ Ouvrir le réglage", action);
        });
    }
    ui.separator();
    ui.label(RichText::new("🔐 Réglages de sécurité").strong());
    ligne(ui, vrai("verrou"), "Code de verrouillage en place", "Pas de code de verrouillage : n'importe qui peut ouvrir le téléphone");
    if !vrai("verrou") {
        reglage(ui, "🔒 Mettre un code", "android.app.action.SET_NEW_PASSWORD");
    }
    ligne(ui, !vrai("adb"), "Débogage USB coupé", "Débogage USB allumé : un ordinateur branché peut tout faire");
    ligne(ui, !vrai("adb_wifi"), "Débogage sans fil coupé", "Débogage sans fil allumé : à couper quand tu ne t'en sers pas");
    if vrai("adb") || vrai("adb_wifi") {
        reglage(ui, "🛠 Options pour les développeurs", "android.settings.APPLICATION_DEVELOPMENT_SETTINGS");
    }
    let certs: i32 = r.get("certificats").and_then(|c| c.parse().ok()).unwrap_or(0);
    ligne(ui, certs <= 0, "Aucun certificat ajouté", &format!("{certs} certificat(s) ajouté(s) : ils permettent d'espionner les sites sécurisés. Si tu ne sais pas d'où ils viennent, supprime-les"));
    if certs > 0 {
        reglage(ui, "📜 Voir les certificats", "android.settings.SECURITY_SETTINGS");
        ui.weak("Sécurité › Autres paramètres › Certificats utilisateur.");
    }
    ligne(ui, vrai("chiffre"), "Téléphone chiffré", "Téléphone pas chiffré : tes fichiers sont lisibles si on le vole");
    ui.colored_label(ORANGE, "📶 2G : réseau ancien et facile à pirater (fausses antennes). Sur Android 14 et plus : Réseau › Cartes SIM › décoche « Autoriser la 2G » (sauf si tu n'as pas de 4G chez toi).");
    reglage(ui, "📶 Réglages des cartes SIM", "android.settings.NETWORK_OPERATOR_SETTINGS");
    ui.separator();
    ui.label(RichText::new("🛡 Protection avancée (Android 16)").strong());
    match r.get("protection_avancee").map(|s| s.as_str()) {
        Some("true") => ui.colored_label(VERT, "✔ Allumée : sécurité maximale."),
        Some("false") => ui.colored_label(ORANGE, "Éteinte. Elle bloque les applis venues d'ailleurs, la 2G, les sites dangereux et protège le téléphone en cas de vol. Un peu plus stricte au quotidien."),
        _ => ui.weak("Pas disponible sur ce téléphone (il faut Android 16)."),
    };
    if r.get("protection_avancee").is_some_and(|s| s == "false") {
        reglage(ui, "🛡 Ouvrir la Protection avancée", "android.settings.SECURITY_ADVANCED_SETTINGS");
        ui.weak("Si l'écran ne s'ouvre pas : Réglages › Sécurité et confidentialité › Protection avancée.");
    }
}

/// Réglages « amélioration » des marques qui envoient des infos au fabricant.
pub fn marque(fabricant: &str) -> &'static str {
    let f = fabricant.to_lowercase();
    if f.contains("samsung") {
        "Samsung : Réglages › Sécurité et confidentialité › Autres paramètres de confidentialité › coupe « Service de personnalisation » et « Envoyer des données de diagnostic »."
    } else if ["xiaomi", "redmi", "poco"].iter().any(|m| f.contains(m)) {
        "Xiaomi : Réglages › Mots de passe et sécurité › Confidentialité › coupe « Programme d'amélioration de l'expérience utilisateur » et les « Recommandations » publicitaires."
    } else if ["oneplus", "oppo", "realme"].iter().any(|m| f.contains(m)) {
        "OnePlus, Oppo, Realme : Réglages › Paramètres supplémentaires › coupe « Programme d'amélioration de l'expérience utilisateur » et « Amélioration de la stabilité du système »."
    } else if ["huawei", "honor"].iter().any(|m| f.contains(m)) {
        "Huawei, Honor : Réglages › Sécurité et confidentialité › Plus › coupe « Programme d'amélioration de l'expérience utilisateur »."
    } else if f.contains("google") {
        "Pixel : Réglages › Confidentialité › coupe « Utilisation et diagnostics »."
    } else {
        "Tape « amélioration » puis « diagnostic » dans la recherche des Réglages, et coupe ce qui envoie des infos au fabricant."
    }
}

pub fn vie_privee(ui: &mut egui::Ui, b: &Bilan) {
    egui::CollapsingHeader::new(RichText::new(format!("📍 Te localisent « tout le temps » : {}", b.position.len())).strong().color(if b.position.is_empty() { VERT } else { ORANGE })).id_salt("pos").default_open(true).show(ui, |ui| {
        ui.weak("Elles savent où tu es même fermées. Dans la fiche : Autorisations › Position › « Seulement si l'appli est en cours d'utilisation ».");
        liste(ui, &b.position, false);
    });
    egui::CollapsingHeader::new(RichText::new(format!("📦 Installées hors des boutiques : {}", b.ailleurs.len())).strong().color(if b.ailleurs.is_empty() { VERT } else { ORANGE })).id_salt("ailleurs").show(ui, |ui| {
        ui.weak("Pas vérifiées par Google Play ni par une autre boutique connue. Garde seulement celles dont tu connais l'origine.");
        for (nom, paquet, source, o) in &b.ailleurs {
            ui.horizontal_wrapped(|ui| {
                ui.strong(nom);
                ui.weak(format!("({source}, {} en 30 jours)", taille(*o)));
                if ui.small_button("🗑 Désinstaller").clicked() {
                    android::desinstaller(paquet);
                }
            });
        }
    });
    ui.separator();
    ui.label(RichText::new("💤 Mise en pause des applis oubliées").strong());
    ui.label("Android peut retirer les autorisations des applis que tu n'ouvres plus, et les mettre en pause. C'est réglé appli par appli : dans la fiche, « Suspendre l'activité si inutilisée ».");
    reglage(ui, "💤 Voir les applis mises en pause", "android.intent.action.MANAGE_UNUSED_APPS");
    ui.separator();
    ui.label(RichText::new("🏭 Ce que ta marque collecte").strong());
    ui.label(marque(b.reglages.get("fabricant").map_or("", |s| s.as_str())));
    ui.weak("Le chemin peut changer selon la version : sinon, utilise la recherche des Réglages.");
    reglage(ui, "⚙ Ouvrir les Réglages", "android.settings.SETTINGS");
    ui.separator();
    ui.label(RichText::new("🔎 Ton compte Google").strong());
    ui.weak("Mettre en pause n'efface pas ce qui est déjà gardé : efface aussi l'historique.");
    for (texte, lien) in [
        ("⏸ Mettre en pause l'activité et les trajets", "https://myaccount.google.com/activitycontrols"),
        ("▶ Historique YouTube", "https://myactivity.google.com/product/youtube"),
        ("🗑 Effacer mon activité", "https://myactivity.google.com/"),
        ("📢 Couper les pubs personnalisées", "https://myadcenter.google.com/"),
    ] {
        if ui.add(egui::Button::new(texte).wrap()).clicked() {
            android::ouvrir_lien(lien);
        }
    }
}

/// État de l'onglet « Notifs ».
#[derive(Default)]
pub struct Notifs {
    mots: Option<String>,
    /// accès aux notifications donné ? (relu toutes les 2 s)
    actif: Option<(bool, std::time::Instant)>,
}

fn fichier(nom: &str) -> std::path::PathBuf {
    crate::outil::chemin("x").with_file_name(nom)
}

impl Notifs {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if self.actif.is_none_or(|(_, t)| t.elapsed().as_secs() >= 2) {
            let a = android::java_texte("Securite", "lecteurs").lines().any(|l| l.ends_with("\tfr.poiscail.outils"));
            self.actif = Some((a, std::time::Instant::now()));
        }
        let actif = self.actif.is_some_and(|x| x.0);
        ui.label("Outils compte qui t'envoie le plus de notifications, et peut faire disparaître celles qui sont de la pub.");
        if !actif {
            ui.colored_label(ORANGE, "Il faut d'abord autoriser Outils à voir les notifications.");
            reglage(ui, "🔔 Autoriser « Outils : filtre anti-pub »", "android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS");
            ui.weak("Active « Outils : filtre anti-pub ». Si Android dit « paramètre restreint » : fiche d'Outils › ⋮ en haut › « Autoriser les paramètres restreints », puis recommence.");
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
            return;
        }
        let mut filtre = std::fs::read_to_string(fichier("notifs_filtre.txt")).is_ok_and(|s| s.trim() == "oui");
        if ui.checkbox(&mut filtre, "🚫 Faire disparaître les notifications de pub").changed() {
            let _ = std::fs::write(fichier("notifs_filtre.txt"), if filtre { "oui" } else { "non" });
        }
        let mots = self.mots.get_or_insert_with(|| std::fs::read_to_string(fichier("notifs_mots.txt")).unwrap_or_else(|_| MOTS_PUB.to_string()));
        egui::CollapsingHeader::new("Mots qui trahissent une pub").id_salt("mots").show(ui, |ui| {
            ui.weak("Une notification qui contient un de ces mots (un par ligne) disparaît. Les messages de tes proches ne les contiennent presque jamais.");
            if ui.add(egui::TextEdit::multiline(mots).desired_width(ui.available_width()).desired_rows(6)).changed() {
                let _ = std::fs::write(fichier("notifs_mots.txt"), mots.as_str());
            }
        });
        if !fichier("notifs_mots.txt").exists() {
            let _ = std::fs::write(fichier("notifs_mots.txt"), mots.as_str());
        }
        let nom = |p: &str| p.rsplit('.').next().unwrap_or(p).to_string();
        let mut compte: Vec<(String, u64)> = std::fs::read_to_string(fichier("notifs_compte.txt")).unwrap_or_default().lines().filter_map(|l| l.split_once('\t').and_then(|(p, n)| Some((nom(p), n.parse().ok()?)))).collect();
        compte.sort_by_key(|x| std::cmp::Reverse(x.1));
        ui.separator();
        ui.label(RichText::new("📊 Qui t'envoie le plus de notifications").strong());
        if compte.is_empty() {
            ui.weak("Rien encore : reviens dans quelques heures.");
        }
        for (n, c) in compte.iter().take(10) {
            ui.label(format!("{n} : {c}"));
        }
        if !compte.is_empty() {
            ui.weak("Trop de notifications d'une appli ? Fiche de l'appli › Notifications : coupe les catégories inutiles.");
        }
        let bloquees = std::fs::read_to_string(fichier("notifs_bloquees.txt")).unwrap_or_default();
        if !bloquees.trim().is_empty() {
            egui::CollapsingHeader::new("🚫 Dernières pubs retirées").id_salt("bloquees").show(ui, |ui| {
                for l in bloquees.lines().take(30) {
                    let (p, t) = l.split_once('\t').unwrap_or(("", l));
                    ui.small(format!("{} : {t}", nom(p)));
                }
            });
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(3));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnait_les_espions() {
        assert_eq!(espion(ESPIONS, "com.thetruth", "").as_deref(), Some("TheTruthSpy"));
        assert_eq!(espion(ESPIONS, "com.inconnu", "31a6ececd97cf39bc4126b8745cd94a7c30bf81c").as_deref(), Some("TheTruthSpy"));
        assert_eq!(espion(ESPIONS, "com.whatsapp", "AAAA"), None);
        assert_eq!(espion(ESPIONS, "com.whatsapp", ""), None);
    }

    #[test]
    fn lit_les_reglages_et_les_marques() {
        let r = cles("verrou=true\nadb=0\nprotection_avancee=\n");
        assert_eq!(r["verrou"], "true");
        assert_eq!(r["protection_avancee"], "");
        assert!(marque("Xiaomi").starts_with("Xiaomi"));
        assert!(marque("motorola").starts_with("Tape"));
    }
}
