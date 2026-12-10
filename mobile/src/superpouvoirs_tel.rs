//! Onglet « Super-pouvoirs » de l'Optimiseur : grâce au débogage sans fil (adb_tel.rs), Outils peut
//! vider le cache de toutes les applis, retirer les applis préinstallées inutiles, fermer de force,
//! interdire l'arrière-plan ou internet à une appli, appliquer les réglages cachés, montrer ce qui
//! empêche le téléphone de dormir et la mémoire de chaque appli, retirer des autorisations en lot
//! et lancer un jeu en mode performance.
use crate::adb_tel;
use crate::android;
use crate::commun::*;
use eframe::egui::{self, RichText};
use std::sync::{Arc, Mutex};

/// Applis préinstallées qu'on peut retirer sans danger (paquet, nom, explication). Elles restent dans
/// le téléphone : « Remettre » les ramène.
pub const INUTILES: &[(&str, &str, &str)] = &[
    ("com.facebook.appmanager", "Facebook App Manager", "Met à jour Facebook en cachette, même sans l'appli."),
    ("com.facebook.services", "Facebook Services", "Envoie des infos à Facebook."),
    ("com.facebook.system", "Facebook App Installer", "Installe Facebook tout seul."),
    ("com.miui.analytics", "Xiaomi Analytics", "Mesure d'audience de Xiaomi."),
    ("com.miui.msa.global", "Xiaomi MSA (pubs)", "Les pubs dans les applis Xiaomi."),
    ("com.xiaomi.mipicks", "GetApps", "Boutique Xiaomi qui pousse des applis."),
    ("com.miui.hybrid", "Quick Apps", "Mini-applis et pubs de Xiaomi."),
    ("com.miui.yellowpage", "Pages jaunes Xiaomi", "Annuaire en ligne inutile en France."),
    ("com.xiaomi.glgm", "Jeux Xiaomi", "Raccourci vers des jeux en pub."),
    ("com.samsung.android.app.tips", "Astuces Samsung", "Notifications d'astuces."),
    ("com.samsung.android.app.spage", "Samsung Free", "Écran de news à gauche de l'accueil."),
    ("com.samsung.android.bixby.agent", "Bixby", "Assistant de Samsung (garde-le si tu t'en sers)."),
    ("com.samsung.android.bixby.wakeup", "Réveil de Bixby", "Écoute « Hi Bixby »."),
    ("com.samsung.android.visionintelligence", "Bixby Vision", "Reconnaissance d'objets dans l'appareil photo."),
    ("com.samsung.android.mateagent", "Galaxy Friends", "Ancien service Samsung inutile."),
    ("com.oneplus.brickmode", "Zen Mode OnePlus", "Mode pause (garde-le si tu t'en sers)."),
    ("com.google.android.apps.tachyon", "Google Meet (ex-Duo)", "Si tu ne fais pas d'appels vidéo avec."),
    ("com.google.android.videos", "Google TV", "Si tu ne loues pas de films chez Google."),
    ("com.google.android.apps.podcasts", "Google Podcasts", "Arrêté par Google."),
    ("com.netflix.partner.activation", "Netflix (activation)", "Service caché qui prépare Netflix."),
    ("com.linkedin.android", "LinkedIn", "Préinstallé sur certains téléphones."),
    ("com.microsoft.skydrive", "OneDrive", "Si tu ne t'en sers pas."),
];

/// Autorisations sensibles qu'on peut retirer en lot (nom, permissions Android).
const AUTORISATIONS: &[(&str, &[&str])] = &[
    ("📷 Caméra", &["android.permission.CAMERA"]),
    ("🎤 Micro", &["android.permission.RECORD_AUDIO"]),
    ("📍 Position", &["android.permission.ACCESS_FINE_LOCATION", "android.permission.ACCESS_COARSE_LOCATION", "android.permission.ACCESS_BACKGROUND_LOCATION"]),
    ("👥 Contacts", &["android.permission.READ_CONTACTS"]),
    ("💬 SMS", &["android.permission.READ_SMS"]),
    ("📞 Journal d'appels", &["android.permission.READ_CALL_LOG"]),
];

/// Les « wake locks » partiels (ce qui garde le téléphone éveillé), d'après `dumpsys batterystats`.
pub fn reveils(texte: &str) -> Vec<String> {
    texte.lines().skip_while(|l| !l.contains("All partial wake locks")).skip(1).take_while(|l| !l.trim().is_empty()).map(|l| l.trim().trim_start_matches("Wake lock ").to_string()).take(15).collect()
}

/// (processus, Ko) d'après `dumpsys meminfo` (« Total PSS by process »).
pub fn memoire_applis(texte: &str) -> Vec<(String, u64)> {
    texte
        .lines()
        .skip_while(|l| !l.contains("Total PSS by process"))
        .skip(1)
        .take_while(|l| !l.trim().is_empty())
        .filter_map(|l| {
            let (k, reste) = l.trim().split_once("K: ")?;
            let ko = k.replace(',', "").parse().ok()?;
            Some((reste.split(" (pid").next()?.to_string(), ko))
        })
        .take(15)
        .collect()
}

fn fichier(nom: &str) -> std::path::PathBuf {
    crate::outil::chemin("x").with_file_name(nom)
}

#[derive(Default)]
pub struct SuperPouvoirs {
    e: Etat,
    /// applis installées (nom, paquet, système, autorisations accordées)
    applis: Arc<Mutex<Option<Vec<android::Appli>>>>,
    choisie: String,
    autorisation: usize,
    coches: Vec<String>,
    /// lignes à afficher (réveils, mémoire)
    lignes: Arc<Mutex<(String, Vec<String>)>>,
    prepare: bool,
}

impl SuperPouvoirs {
    fn lancer(&self, attente: &str, cmds: Vec<String>, fini: impl FnOnce(Vec<String>) -> String + Send + 'static) {
        en_fond(&self.e, attente, move || {
            let c: Vec<&str> = cmds.iter().map(|s| s.as_str()).collect();
            adb_tel::executer(&c).map(fini)
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if !self.prepare {
            self.prepare = true;
            std::thread::spawn(adb_tel::preparer);
        }
        let occupe = etat_ui(ui, &self.e);
        if !adb_tel::associe() {
            ui.label("Avec le « débogage sans fil » d'Android, Outils peut se connecter à ton téléphone comme un ordinateur et faire ce qu'une appli normale ne peut pas. À faire une seule fois :");
            ui.label("1. Le téléphone doit être en Wi-Fi, et les options pour les développeurs visibles (Réglages › À propos › touche 7 fois « Numéro de build »).");
            ui.label("2. Touche « Associer » ci-dessous : une notification d'Outils apparaît.");
            ui.label("3. Dans les options pour les développeurs : allume « Débogage sans fil », ouvre-le, puis « Associer l'appareil avec un code d'association ».");
            ui.label("4. Sans fermer cet écran, descends le volet des notifications : « Taper le code » dans celle d'Outils, et tape les 6 chiffres.");
            // le code se tape dans une notification : sans elles, l'association ne peut pas marcher
            if android::version_android() >= 33 && !autorisation(ui, &["android.permission.POST_NOTIFICATIONS"], "Le code se tape dans une notification d'Outils : autorise d'abord les notifications.", "🔔 Autoriser les notifications") {
                return;
            }
            if !occupe && gros_bouton(ui, "🔗 Associer") {
                en_fond(&self.e, "J'attends le code dans la notification…", adb_tel::associer);
            }
            if ui.add(egui::Button::new("🛠 Ouvrir les options pour les développeurs").wrap()).clicked() {
                android::ouvrir_reglage("android.settings.APPLICATION_DEVELOPMENT_SETTINGS", false);
            }
            ui.weak("Rien ne sort du téléphone : Outils se parle à lui-même. Ensuite, Outils allume le débogage sans fil seulement pendant une action, et le recoupe tout de suite.");
            return;
        }
        if occupe {
            return;
        }
        let liste = self.applis.lock().unwrap().clone();
        let Some(applis) = liste else {
            let r = self.applis.clone();
            *r.lock().unwrap() = Some(vec![]);
            std::thread::spawn(move || {
                let mut v = android::applis();
                v.sort_by(|a, b| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()));
                *r.lock().unwrap() = Some(v);
            });
            return;
        };

        if gros_bouton(ui, "🧹 Vider le cache de toutes les applis") {
            let avant = libre();
            self.lancer("Je vide les caches…", vec!["pm trim-caches 999999999999".into()], move |_| format!("✔ {} libérés", taille(libre().saturating_sub(avant))));
        }
        if ui.add(egui::Button::new("⏹ Fermer toutes les applis en arrière-plan").wrap()).clicked() {
            self.lancer("Je ferme…", vec!["am kill-all".into()], |_| "✔ Applis en arrière-plan fermées".into());
        }

        egui::CollapsingHeader::new(RichText::new("📦 Applis préinstallées inutiles").strong()).id_salt("inutiles").show(ui, |ui| {
            ui.weak("Retirées pour toi seulement : elles restent cachées dans le téléphone, « Remettre » les ramène (et une remise à zéro aussi).");
            let retirees: Vec<String> = std::fs::read_to_string(fichier("applis_retirees.txt")).unwrap_or_default().lines().map(String::from).collect();
            let mut rien = true;
            for (p, nom, aide) in INUTILES {
                let la = applis.iter().any(|a| a.paquet == *p);
                let retiree = retirees.iter().any(|r| r == p);
                if !la && !retiree {
                    continue;
                }
                rien = false;
                ui.horizontal_wrapped(|ui| {
                    ui.strong(*nom);
                    if la && ui.small_button("🗑 Retirer").clicked() {
                        let p = p.to_string();
                        self.lancer("Je retire…", vec![format!("pm uninstall -k --user 0 {p}")], move |s| {
                            let mut r: Vec<String> = std::fs::read_to_string(fichier("applis_retirees.txt")).unwrap_or_default().lines().map(String::from).collect();
                            r.push(p);
                            let _ = std::fs::write(fichier("applis_retirees.txt"), r.join("\n"));
                            s.join(" ").trim().to_string()
                        });
                        *self.applis.lock().unwrap() = None;
                    }
                    if retiree && !la && ui.small_button("↩ Remettre").clicked() {
                        let p = p.to_string();
                        self.lancer("Je remets…", vec![format!("cmd package install-existing {p}")], move |s| {
                            let r: Vec<String> = std::fs::read_to_string(fichier("applis_retirees.txt")).unwrap_or_default().lines().filter(|x| *x != p).map(String::from).collect();
                            let _ = std::fs::write(fichier("applis_retirees.txt"), r.join("\n"));
                            s.join(" ").trim().to_string()
                        });
                        *self.applis.lock().unwrap() = None;
                    }
                });
                ui.weak(*aide);
            }
            if rien {
                ui.colored_label(VERT, "✔ Aucune appli inutile connue sur ce téléphone.");
            }
        });

        egui::CollapsingHeader::new(RichText::new("🎯 Une appli au choix").strong()).id_salt("une").show(ui, |ui| {
            let perso: Vec<&android::Appli> = applis.iter().filter(|a| !a.systeme).collect();
            let nom = perso.iter().find(|a| a.paquet == self.choisie).map_or("Choisir une appli…".to_string(), |a| a.nom.clone());
            egui::ComboBox::from_id_salt("appli").selected_text(nom).width(ui.available_width().min(300.0)).show_ui(ui, |ui| {
                for a in &perso {
                    ui.selectable_value(&mut self.choisie, a.paquet.clone(), &a.nom);
                }
            });
            let p = self.choisie.clone();
            if !adb_tel::sur(&p) {
                return;
            }
            let mut actions: Vec<(&str, Vec<String>, &str)> = vec![
                ("⏹ Fermer de force", vec![format!("am force-stop {p}")], "✔ Fermée"),
                ("🚫 Interdire l'arrière-plan", vec![format!("cmd appops set {p} RUN_ANY_IN_BACKGROUND ignore")], "✔ Elle ne tournera plus en arrière-plan"),
                ("✅ Autoriser l'arrière-plan", vec![format!("cmd appops set {p} RUN_ANY_IN_BACKGROUND allow")], "✔ Arrière-plan autorisé"),
                ("🎮 Mode jeu", vec![format!("cmd game mode performance {p}"), "am kill-all".into(), format!("monkey -p {p} -c android.intent.category.LAUNCHER 1")], "✔ Mode performance, le reste est fermé"),
            ];
            if android::version_android() >= 34 {
                actions.push(("📵 Couper internet", vec!["cmd connectivity set-chain3-enabled true".into(), format!("cmd connectivity set-package-networking-enabled false {p}")], "✔ Internet coupé pour elle (jusqu'au redémarrage)"));
                actions.push(("🌐 Rendre internet", vec![format!("cmd connectivity set-package-networking-enabled true {p}")], "✔ Internet rendu"));
            }
            ui.horizontal_wrapped(|ui| {
                for (titre, cmds, ok) in actions {
                    if ui.button(titre).clicked() {
                        self.lancer("Un instant…", cmds, move |_| ok.to_string());
                    }
                }
            });
            ui.weak("Mode jeu : pour les jeux qui le gèrent, il passe en mode performance (Android 12 et plus), ferme le reste et lance le jeu.");
            if android::version_android() < 34 {
                ui.weak("Couper internet pour une seule appli demande Android 14.");
            }
        });

        egui::CollapsingHeader::new(RichText::new("⚙ Réglages cachés en un bouton").strong()).id_salt("reglages").show(ui, |ui| {
            ui.label("Animations à 0,5x, applis en cache gelées et données mobiles plus toujours allumées.");
            ui.horizontal_wrapped(|ui| {
                if ui.button("✨ Appliquer").clicked() {
                    let c = ["window_animation_scale 0.5", "transition_animation_scale 0.5", "animator_duration_scale 0.5", "cached_apps_freezer enabled", "mobile_data_always_on 0"].iter().map(|x| format!("settings put global {x}")).collect();
                    self.lancer("J'applique…", c, |_| "✔ Appliqué (le gel des applis marche après un redémarrage)".into());
                }
                if ui.button("↩ Comme avant").clicked() {
                    // « delete » rend à Android son réglage d'origine (pas forcément 1)
                    let c = ["window_animation_scale", "transition_animation_scale", "animator_duration_scale", "cached_apps_freezer", "mobile_data_always_on"].iter().map(|x| format!("settings delete global {x}")).collect();
                    self.lancer("Je remets…", c, |_| "✔ Remis comme avant".into());
                }
            });
        });

        egui::CollapsingHeader::new(RichText::new("🌙 Ce qui empêche le téléphone de dormir").strong()).id_salt("reveils").show(ui, |ui| {
            if ui.button("🔍 Regarder").clicked() {
                let l = self.lignes.clone();
                self.lancer("Je regarde…", vec!["dumpsys batterystats --charged | grep -A 20 'All partial wake locks'".into()], move |s| {
                    let v = reveils(&s.join("\n"));
                    let n = v.len();
                    *l.lock().unwrap() = ("reveils".into(), v);
                    format!("{n} réveil(s) depuis la dernière charge complète")
                });
            }
            self.afficher(ui, "reveils", "Chaque ligne : qui garde le téléphone éveillé et combien de temps. Un nom d'appli en haut de liste vide ta batterie : ferme-la de force ou interdis-lui l'arrière-plan.");
        });

        egui::CollapsingHeader::new(RichText::new("🧠 Mémoire utilisée par chaque appli").strong()).id_salt("memoire").show(ui, |ui| {
            if ui.button("🔍 Regarder").clicked() {
                let l = self.lignes.clone();
                self.lancer("Je mesure…", vec!["dumpsys meminfo | grep -A 30 'Total PSS by process'".into()], move |s| {
                    let v: Vec<String> = memoire_applis(&s.join("\n")).into_iter().map(|(p, k)| format!("{} : {}", p, taille(k * 1024))).collect();
                    *l.lock().unwrap() = ("memoire".into(), v);
                    String::new()
                });
            }
            self.afficher(ui, "memoire", "Les plus gourmandes en haut.");
        });

        egui::CollapsingHeader::new(RichText::new("🔐 Retirer des autorisations en lot").strong()).id_salt("autorisations").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, (nom, _)) in AUTORISATIONS.iter().enumerate() {
                    if ui.selectable_value(&mut self.autorisation, k, *nom).changed() {
                        self.coches.clear();
                    }
                }
            });
            let perms = AUTORISATIONS[self.autorisation].1;
            let ont: Vec<&android::Appli> = applis.iter().filter(|a| !a.systeme && a.paquet != "fr.poiscail.outils" && a.accordees.iter().any(|x| perms.contains(&x.as_str()))).collect();
            if ont.is_empty() {
                ui.colored_label(VERT, "✔ Aucune appli n'a cette autorisation.");
            }
            for a in &ont {
                let mut c = self.coches.contains(&a.paquet);
                if ui.checkbox(&mut c, &a.nom).changed() {
                    if c { self.coches.push(a.paquet.clone()) } else { self.coches.retain(|p| p != &a.paquet) }
                }
            }
            if !self.coches.is_empty() && ui.button(format!("🔐 Retirer à {} appli(s)", self.coches.len())).clicked() {
                let c: Vec<String> = self.coches.iter().filter(|p| adb_tel::sur(p)).flat_map(|p| perms.iter().map(move |x| format!("pm revoke {p} {x}"))).collect();
                let n = self.coches.len();
                self.coches.clear();
                *self.applis.lock().unwrap() = None;
                self.lancer("Je retire…", c, move |_| format!("✔ Retirée à {n} appli(s) : elles la redemanderont si elles en ont besoin"));
            }
        });

        ui.separator();
        if android::java_texte("SuperPouvoirs", "peutAllumer") == "oui" {
            ui.weak("🔌 Outils allume le débogage sans fil seulement pendant une action, puis le recoupe.");
        } else {
            ui.weak("🔌 Allume le débogage sans fil avant d'utiliser ces boutons, et coupe-le après.");
        }
        if ui.small_button("Oublier l'association").clicked() {
            let _ = std::fs::remove_file(fichier("adb_associe"));
        }
    }

    fn afficher(&self, ui: &mut egui::Ui, quoi: &str, aide: &str) {
        let (q, v) = self.lignes.lock().unwrap().clone();
        if q == quoi && !v.is_empty() {
            ui.weak(aide);
            for l in v {
                ui.small(l);
            }
        }
    }
}

fn libre() -> u64 {
    let c = std::ffi::CString::new(android::STOCKAGE).unwrap();
    #[cfg(unix)]
    {
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0 {
            return s.f_bavail as u64 * s.f_frsize as u64;
        }
    }
    let _ = c;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_reveils_et_la_memoire() {
        let b = "Statistics\n  All partial wake locks:\n  Wake lock 1000 *alarm*: 1h 2m realtime\n  Wake lock u0a123 com.whatsapp: 12m\n\n  Other\n";
        assert_eq!(reveils(b), ["1000 *alarm*: 1h 2m realtime", "u0a123 com.whatsapp: 12m"]);
        let m = "Total PSS by process:\n    312,345K: com.whatsapp (pid 1234 / activities)\n     98,000K: system (pid 1000)\n\nTotal PSS by OOM adjustment:\n";
        assert_eq!(memoire_applis(m), [("com.whatsapp".to_string(), 312_345), ("system".to_string(), 98_000)]);
    }

    #[test]
    fn liste_des_inutiles_propre() {
        assert!(INUTILES.iter().all(|x| crate::adb_tel::sur(x.0)));
    }
}
