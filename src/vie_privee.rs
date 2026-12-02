//! Vie privée (Windows) : cookies d'un site (708), sites et programmes qui ont accès à la webcam et au micro (709),
//! bac à sable pour un fichier douteux (711), historique des connexions au PC (712), effacer les traces (719),
//! adresses e-mail jetables (720).
use crate::outil::{base, hasard, Cat, Outil};
use eframe::egui::{self, Color32, RichText};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type Tache = Arc<Mutex<Option<Result<String, String>>>>;

fn lancer_ps(t: &Tache, script: String) {
    *t.lock().unwrap() = None;
    let t = t.clone();
    std::thread::spawn(move || {
        let r = crate::optimiseur::ps(&script);
        *t.lock().unwrap() = Some(r);
    });
}

fn env(n: &str) -> PathBuf {
    PathBuf::from(std::env::var(n).unwrap_or_default())
}

/// Navigateurs installés : nom, programme, page des données des sites, dossier « User Data » (Chromium).
fn navigateurs() -> Vec<(&'static str, PathBuf, &'static str, Option<PathBuf>)> {
    let (pf, pf86, la) = (env("ProgramFiles"), env("ProgramFiles(x86)"), env("LOCALAPPDATA"));
    let liste: [(&str, Vec<PathBuf>, &str, Option<PathBuf>); 4] = [
        ("Chrome", vec![pf.join(r"Google\Chrome\Application\chrome.exe"), pf86.join(r"Google\Chrome\Application\chrome.exe"), la.join(r"Google\Chrome\Application\chrome.exe")], "chrome://settings/content/all?searchSubpage=", Some(la.join(r"Google\Chrome\User Data"))),
        ("Edge", vec![pf86.join(r"Microsoft\Edge\Application\msedge.exe"), pf.join(r"Microsoft\Edge\Application\msedge.exe")], "edge://settings/siteData?search=", Some(la.join(r"Microsoft\Edge\User Data"))),
        ("Brave", vec![pf.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"), la.join(r"BraveSoftware\Brave-Browser\Application\brave.exe")], "brave://settings/content/all?searchSubpage=", Some(la.join(r"BraveSoftware\Brave-Browser\User Data"))),
        ("Firefox", vec![pf.join(r"Mozilla Firefox\firefox.exe"), pf86.join(r"Mozilla Firefox\firefox.exe")], "about:preferences#privacy", None),
    ];
    liste.into_iter().filter_map(|(n, ps, u, d)| ps.into_iter().find(|p| p.is_file()).map(|p| (n, p, u, d))).collect()
}

/// « https://www.exemple.fr/page » → « exemple.fr ».
pub fn domaine(s: &str) -> String {
    let s = s.trim().to_lowercase();
    let s = s.split("://").last().unwrap_or("");
    let s = s.split(['/', '?', '#', ':']).next().unwrap_or("");
    s.trim_start_matches("www.").to_string()
}

/// Sites autorisés (1) ou bloqués (2) pour la caméra et le micro, lus dans les « Preferences » d'un profil Chromium.
pub fn sites_media(prefs: &serde_json::Value) -> Vec<(String, &'static str, bool)> {
    let mut v = vec![];
    for (cle, quoi) in [("media_stream_camera", "📷 caméra"), ("media_stream_mic", "🎤 micro")] {
        if let Some(o) = prefs.pointer(&format!("/profile/content_settings/exceptions/{cle}")).and_then(|x| x.as_object()) {
            for (site, val) in o {
                match val.get("setting").and_then(|s| s.as_i64()) {
                    Some(1) => v.push((site.split(',').next().unwrap_or(site).to_string(), quoi, true)),
                    Some(2) => v.push((site.split(',').next().unwrap_or(site).to_string(), quoi, false)),
                    _ => {}
                }
            }
        }
    }
    v.sort();
    v
}

fn echapper_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Fichier de configuration du bac à sable Windows : le dossier du fichier en lecture seule, le fichier ouvert au démarrage.
pub fn wsb(fichier: &Path, reseau: bool) -> String {
    let dossier = fichier.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let nom = fichier.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    format!(
        "<Configuration>\n  <Networking>{}</Networking>\n  <ClipboardRedirection>Disable</ClipboardRedirection>\n  <MappedFolders>\n    <MappedFolder>\n      <HostFolder>{}</HostFolder>\n      <SandboxFolder>C:\\Douteux</SandboxFolder>\n      <ReadOnly>true</ReadOnly>\n    </MappedFolder>\n  </MappedFolders>\n  <LogonCommand>\n    <Command>explorer.exe \"C:\\Douteux\\{}\"</Command>\n  </LogonCommand>\n</Configuration>\n",
        if reseau { "Enable" } else { "Disable" },
        echapper_xml(&dossier),
        echapper_xml(&nom)
    )
}

const SERVICES: [(&str, &str, &str); 6] = [
    ("YOPmail", "https://yopmail.com/fr/", "Français, sans inscription : choisis n'importe quel nom, la boîte existe déjà."),
    ("Maildrop", "https://maildrop.cc/", "Pareil que YOPmail, en anglais, bloque la publicité."),
    ("Temp-Mail", "https://temp-mail.org/fr/", "Te donne une adresse au hasard qui change quand tu veux."),
    ("10 Minute Mail", "https://10minutemail.com/", "L'adresse disparaît au bout de 10 minutes (prolongeable)."),
    ("Guerrilla Mail", "https://www.guerrillamail.com/fr/", "Ancien et fiable ; permet aussi d'envoyer un message."),
    ("Mailinator", "https://www.mailinator.com/", "Boîtes publiques : tout le monde peut les lire."),
];

const SYL: [&str; 20] = ["ba", "lu", "ko", "mi", "ra", "zo", "ti", "pe", "nu", "fa", "do", "ri", "sa", "ve", "jo", "ki", "mo", "la", "nu", "go"];

fn pseudo_hasard() -> String {
    let n: String = (0..4).map(|_| SYL[hasard(SYL.len() as u64) as usize]).collect();
    format!("{n}{}", 100 + hasard(900))
}

const TRACES: [(&str, &str); 6] = [
    ("Documents et dossiers récents", "Les raccourcis « récents » de l'explorateur et des listes de la barre des tâches."),
    ("Commandes de la fenêtre Exécuter (Win+R)", "La liste des commandes déjà tapées."),
    ("Adresses tapées dans l'explorateur", "Les chemins tapés dans la barre d'adresse de l'explorateur."),
    ("Recherches de l'explorateur", "Les mots cherchés dans l'explorateur de fichiers."),
    ("Fichiers temporaires", "Le dossier TEMP (les fichiers encore utilisés sont laissés)."),
    ("Presse-papiers et son historique", "Ce qui est copié en ce moment et l'historique Win+V."),
];

fn vider_dossier(d: &Path) -> (u32, u64) {
    let (mut n, mut o) = (0, 0);
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        let t = e.metadata().map(|m| m.len()).unwrap_or(0);
        let ok = if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { std::fs::remove_file(&p).is_ok() };
        if ok {
            n += 1;
            o += t;
        }
    }
    (n, o)
}

fn effacer(choix: [bool; 6]) -> String {
    let mut bilan = vec![];
    let recent = env("APPDATA").join(r"Microsoft\Windows\Recent");
    if choix[0] {
        let mut n = 0;
        for d in [recent.clone(), recent.join("AutomaticDestinations"), recent.join("CustomDestinations")] {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                if e.path().is_file() && std::fs::remove_file(e.path()).is_ok() {
                    n += 1;
                }
            }
        }
        bilan.push(format!("{n} éléments récents effacés"));
    }
    let reg = |cle: &str, valeurs: bool| {
        let mut c = std::process::Command::new("reg");
        c.arg("delete").arg(format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\{cle}"));
        if valeurs {
            c.arg("/va");
        }
        c.arg("/f");
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000).output().map(|o| o.status.success()).unwrap_or(false)
    };
    if choix[1] {
        bilan.push(if reg("RunMRU", true) { "commandes Exécuter effacées".into() } else { "rien à effacer dans Exécuter".to_string() });
    }
    if choix[2] {
        bilan.push(if reg("TypedPaths", true) { "adresses tapées effacées".into() } else { "aucune adresse tapée".to_string() });
    }
    if choix[3] {
        bilan.push(if reg("WordWheelQuery", false) { "recherches effacées".into() } else { "aucune recherche enregistrée".to_string() });
    }
    if choix[4] {
        let (n, o) = vider_dossier(&std::env::temp_dir());
        bilan.push(format!("{n} fichiers temporaires effacés ({})", crate::disque::taille_lisible(o)));
    }
    if choix[5] {
        let r = crate::optimiseur::ps("Set-Clipboard -Value $null -ErrorAction SilentlyContinue\n[void][Windows.ApplicationModel.DataTransfer.Clipboard,Windows.ApplicationModel.DataTransfer,ContentType=WindowsRuntime]\n[void][Windows.ApplicationModel.DataTransfer.Clipboard]::ClearHistory()");
        bilan.push(if r.is_ok() { "presse-papiers vidé".into() } else { "presse-papiers vidé (historique : à vider avec Win+V)".to_string() });
    }
    format!("✅ {}.", bilan.join(", "))
}

const SCRIPT_MEDIA: &str = r#"
$r=@()
foreach($cap in 'webcam','microphone'){
  $b="HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\$cap"
  if(!(Test-Path $b)){continue}
  $g=(Get-ItemProperty $b -ErrorAction SilentlyContinue).Value
  $r+=[pscustomobject]@{cap=$cap;nom='*';dernier='';valeur="$g";encours=$false}
  foreach($k in Get-ChildItem $b -ErrorAction SilentlyContinue){
    if($k.PSChildName -eq 'NonPackaged'){ $ks=@(Get-ChildItem $k.PSPath -ErrorAction SilentlyContinue) } else { $ks=@($k) }
    foreach($e in $ks){
      $p=Get-ItemProperty $e.PSPath -ErrorAction SilentlyContinue
      $d=''; $en=$false
      if($p.LastUsedTimeStart){ $d=[DateTime]::FromFileTime([int64]$p.LastUsedTimeStart).ToString('dd/MM/yyyy HH:mm'); $en=($p.LastUsedTimeStop -eq 0) }
      $r+=[pscustomobject]@{cap=$cap;nom=($e.PSChildName -replace '#','\');dernier=$d;valeur="$($p.Value)";encours=$en}
    }
  }
}
ConvertTo-Json -InputObject @($r) -Compress
"#;

const SCRIPT_CONNEXIONS: &str = r#"
$debut=(Get-Date).AddDays(-14)
$r=@()
$ev=Get-WinEvent -FilterHashtable @{LogName='System'; Id=7001,7002,12,13,42,1; StartTime=$debut} -MaxEvents 400 -ErrorAction SilentlyContinue
foreach($e in $ev){
  if($e.ProviderName -in 'Microsoft-Windows-Winlogon','Microsoft-Windows-Kernel-General','Microsoft-Windows-Kernel-Power','Microsoft-Windows-Power-Troubleshooter'){
    $r+=[pscustomobject]@{t=$e.TimeCreated.ToString('yyyy-MM-dd HH:mm');id=$e.Id;p=$e.ProviderName}
  }
}
$echecs=-1
try { $echecs=@(Get-WinEvent -FilterHashtable @{LogName='Security'; Id=4625; StartTime=$debut} -MaxEvents 200 -ErrorAction Stop).Count } catch { if($_.Exception.Message -match 'No events'){ $echecs=0 } }
ConvertTo-Json -InputObject @{ev=@($r); echecs=$echecs} -Compress -Depth 3
"#;

fn evenement(id: i64, p: &str) -> Option<(&'static str, &'static str)> {
    Some(match (id, p) {
        (7001, _) => ("🔓", "Ouverture de session"),
        (7002, _) => ("🔒", "Fermeture de session"),
        (12, "Microsoft-Windows-Kernel-General") => ("🟢", "Démarrage du PC"),
        (13, "Microsoft-Windows-Kernel-General") => ("🔴", "Arrêt du PC"),
        (42, "Microsoft-Windows-Kernel-Power") => ("💤", "Mise en veille"),
        (1, "Microsoft-Windows-Power-Troubleshooter") => ("☀", "Sortie de veille"),
        _ => return None,
    })
}

pub struct ViePrivee {
    onglet: usize,
    site: String,
    media: Tache,
    connexions: Tache,
    fichier: Option<PathBuf>,
    reseau: bool,
    traces: [bool; 6],
    bilan: String,
    pseudo: String,
    message: String,
}

impl ViePrivee {
    pub fn new() -> Self {
        ViePrivee { onglet: 0, site: String::new(), media: Arc::default(), connexions: Arc::default(), fichier: None, reseau: false, traces: [true, true, true, true, true, false], bilan: String::new(), pseudo: pseudo_hasard(), message: String::new() }
    }

    fn ui_cookies(&mut self, ui: &mut egui::Ui) {
        ui.label("Efface les cookies et les données d'un seul site (pour te déconnecter, ou s'il te suit trop), sans toucher aux autres.");
        ui.horizontal(|ui| {
            ui.label("Site :");
            ui.add(egui::TextEdit::singleline(&mut self.site).hint_text("exemple.fr"));
        });
        let d = domaine(&self.site);
        let nav = navigateurs();
        if nav.is_empty() {
            ui.label("Aucun navigateur connu trouvé (Chrome, Edge, Brave, Firefox).");
        }
        ui.horizontal_wrapped(|ui| {
            for (n, exe, page, _) in &nav {
                if ui.add_enabled(!d.is_empty() || *n == "Firefox", egui::Button::new(format!("Ouvrir dans {n}"))).clicked() {
                    let url = if page.ends_with('=') { format!("{page}{d}") } else { page.to_string() };
                    let _ = std::process::Command::new(exe).arg(url).spawn();
                    ui.ctx().copy_text(d.clone());
                }
            }
        });
        ui.add_space(6.0);
        ui.weak("Le navigateur s'ouvre sur ses réglages, déjà filtrés sur ce site : clique sur la corbeille 🗑 à côté du site.");
        ui.weak("Firefox : « Gérer les données… » dans la page qui s'ouvre, puis colle le nom du site (il est déjà copié).");
    }

    fn ui_media(&mut self, ui: &mut egui::Ui) {
        ui.label("Qui a le droit d'utiliser ta webcam et ton micro, et quand ils s'en sont servis pour la dernière fois.");
        if ui.button("🔄 Vérifier").clicked() || (self.media.lock().unwrap().is_none() && !ui.ctx().memory(|m| m.data.get_temp::<bool>(egui::Id::new("media_lance")).unwrap_or(false))) {
            ui.ctx().memory_mut(|m| m.data.insert_temp(egui::Id::new("media_lance"), true));
            lancer_ps(&self.media, SCRIPT_MEDIA.into());
        }
        let r = self.media.lock().unwrap().clone();
        match r {
            None => {
                ui.spinner();
            }
            Some(Err(e)) => {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            Some(Ok(j)) => {
                let v: Vec<serde_json::Value> = serde_json::from_str(j.trim()).unwrap_or_default();
                for (cap, titre) in [("webcam", "📷 Webcam"), ("microphone", "🎤 Micro")] {
                    ui.add_space(6.0);
                    ui.label(RichText::new(titre).strong());
                    let general = v.iter().find(|x| x["cap"] == cap && x["nom"] == "*").and_then(|x| x["valeur"].as_str()).unwrap_or("");
                    if general == "Deny" {
                        ui.colored_label(Color32::LIGHT_GREEN, "Coupé pour tout le PC.");
                    }
                    let mut lignes: Vec<&serde_json::Value> = v.iter().filter(|x| x["cap"] == cap && x["nom"] != "*" && x["dernier"].as_str().is_some_and(|d| !d.is_empty())).collect();
                    lignes.sort_by_key(|x| std::cmp::Reverse(x["dernier"].as_str().map(|d| format!("{}{}{}", &d[6..10], &d[3..5], &d[0..2]) + &d[11..]).unwrap_or_default()));
                    if lignes.is_empty() {
                        ui.weak("Aucun programme ne s'en est servi.");
                    }
                    egui::Grid::new(format!("media_{cap}")).striped(true).show(ui, |ui| {
                        for x in lignes {
                            let nom = x["nom"].as_str().unwrap_or("");
                            let court = nom.rsplit('\\').next().unwrap_or(nom);
                            ui.label(court).on_hover_text(nom);
                            if x["encours"].as_bool() == Some(true) {
                                ui.colored_label(Color32::from_rgb(240, 90, 90), "● en ce moment");
                            } else {
                                ui.label(format!("dernière fois : {}", x["dernier"].as_str().unwrap_or("")));
                            }
                            ui.label(if x["valeur"] == "Deny" { "refusé" } else { "autorisé" });
                            ui.end_row();
                        }
                    });
                }
                ui.horizontal(|ui| {
                    if ui.button("⚙ Réglages de la webcam").clicked() {
                        let _ = std::process::Command::new("explorer").arg("ms-settings:privacy-webcam").spawn();
                    }
                    if ui.button("⚙ Réglages du micro").clicked() {
                        let _ = std::process::Command::new("explorer").arg("ms-settings:privacy-microphone").spawn();
                    }
                });
            }
        }
        ui.separator();
        ui.label(RichText::new("🌐 Sites web (navigateurs)").strong());
        for (n, exe, _, donnees) in navigateurs() {
            let Some(d) = donnees else { continue };
            let profils: Vec<PathBuf> = std::fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("Preferences").is_file()).collect();
            let mut sites = vec![];
            for p in &profils {
                if let Ok(t) = std::fs::read_to_string(p.join("Preferences")) {
                    if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
                        sites.extend(sites_media(&j));
                    }
                }
            }
            sites.dedup();
            ui.horizontal(|ui| {
                ui.label(RichText::new(n).strong());
                if ui.small_button("ouvrir les réglages").clicked() {
                    let page = match n {
                        "Edge" => "edge://settings/content/camera",
                        "Brave" => "brave://settings/content/camera",
                        _ => "chrome://settings/content/camera",
                    };
                    let _ = std::process::Command::new(&exe).arg(page).spawn();
                }
            });
            if sites.is_empty() {
                ui.weak("  aucun site n'a demandé la caméra ou le micro");
            }
            for (s, quoi, ok) in sites {
                ui.label(format!("  {quoi} · {s} : {}", if ok { "✅ autorisé" } else { "⛔ bloqué" }));
            }
        }
    }

    fn ui_bac(&mut self, ui: &mut egui::Ui) {
        ui.label("Ouvre un fichier douteux (pièce jointe, programme téléchargé…) dans un Windows jetable : tout est effacé quand tu fermes la fenêtre, ton vrai PC n'est pas touché.");
        let exe = env("SystemRoot").join(r"System32\WindowsSandbox.exe");
        if !exe.is_file() {
            ui.colored_label(Color32::from_rgb(230, 160, 60), "Le bac à sable de Windows n'est pas activé sur ce PC.");
            ui.label("Il existe sur Windows Pro, Éducation et Entreprise (pas sur Windows Famille). Pour l'activer : coche « Bac à sable Windows » dans la fenêtre qui s'ouvre, puis redémarre.");
            if ui.button("⚙ Fonctionnalités de Windows").clicked() {
                let _ = std::process::Command::new("optionalfeatures.exe").spawn();
            }
            ui.separator();
        }
        ui.horizontal(|ui| {
            if ui.button("📂 Choisir le fichier douteux").clicked() {
                self.fichier = rfd::FileDialog::new().pick_file();
            }
            if let Some(f) = &self.fichier {
                ui.label(f.display().to_string());
            }
        });
        ui.checkbox(&mut self.reseau, "Laisser internet dans le bac à sable (déconseillé pour un fichier suspect)");
        if let Some(f) = self.fichier.clone() {
            if ui.add_enabled(exe.is_file(), egui::Button::new(RichText::new("🧪 Ouvrir dans le bac à sable").strong())).clicked() {
                let d = base().join("bac_a_sable");
                let _ = std::fs::create_dir_all(&d);
                let p = d.join("ouvrir.wsb");
                self.message = match std::fs::write(&p, wsb(&f, self.reseau)) {
                    Ok(_) => {
                        crate::outil::ouvrir(&p);
                        "Le bac à sable démarre (environ 20 secondes), puis le fichier s'ouvre tout seul. Son dossier y est en lecture seule.".into()
                    }
                    Err(e) => format!("✖ {e}"),
                };
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }

    fn ui_connexions(&mut self, ui: &mut egui::Ui) {
        ui.label("Quand ton PC a été allumé, ouvert, mis en veille et éteint ces 14 derniers jours. Une ligne au milieu de la nuit alors que tu dormais ? Quelqu'un s'en est peut-être servi.");
        if ui.button("🔄 Lire le journal").clicked() || (self.connexions.lock().unwrap().is_none() && !ui.ctx().memory(|m| m.data.get_temp::<bool>(egui::Id::new("cx_lance")).unwrap_or(false))) {
            ui.ctx().memory_mut(|m| m.data.insert_temp(egui::Id::new("cx_lance"), true));
            lancer_ps(&self.connexions, SCRIPT_CONNEXIONS.into());
        }
        let r = self.connexions.lock().unwrap().clone();
        match r {
            None => {
                ui.spinner();
            }
            Some(Err(e)) => {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            Some(Ok(j)) => {
                let v: serde_json::Value = serde_json::from_str(j.trim()).unwrap_or_default();
                match v["echecs"].as_i64() {
                    Some(-1) | None => ui.weak("Mots de passe ratés : lance Outils en administrateur pour les voir."),
                    Some(0) => ui.colored_label(Color32::LIGHT_GREEN, "✅ Aucun mot de passe raté en 14 jours."),
                    Some(n) => ui.colored_label(Color32::from_rgb(240, 160, 60), format!("⚠ {n} essai(s) de mot de passe raté(s) en 14 jours.")),
                };
                let mut ev: Vec<(String, &str, &str)> = v["ev"].as_array().into_iter().flatten().filter_map(|e| {
                    let (ic, t) = evenement(e["id"].as_i64()?, e["p"].as_str()?)?;
                    Some((e["t"].as_str()?.to_string(), ic, t))
                }).collect();
                ev.sort_by(|a, b| b.0.cmp(&a.0));
                egui::ScrollArea::vertical().max_height(ui.available_height() - 10.0).show(ui, |ui| {
                    let mut jour = String::new();
                    for (t, ic, quoi) in ev {
                        if t.len() < 16 {
                            continue;
                        }
                        if t[..10] != jour {
                            jour = t[..10].to_string();
                            ui.add_space(4.0);
                            ui.label(RichText::new(format!("{}/{}/{}", &jour[8..10], &jour[5..7], &jour[..4])).strong());
                        }
                        let h: u32 = t[11..13].parse().unwrap_or(12);
                        let nuit = h < 6;
                        let txt = format!("   {} {ic} {quoi}{}", &t[11..16], if nuit { "   ⚠ en pleine nuit" } else { "" });
                        if nuit {
                            ui.colored_label(Color32::from_rgb(240, 160, 60), txt);
                        } else {
                            ui.label(txt);
                        }
                    }
                });
            }
        }
    }

    fn ui_traces(&mut self, ui: &mut egui::Ui) {
        ui.label("Efface ce que Windows garde de ce que tu as fait : derniers fichiers ouverts, commandes, recherches… Tes fichiers eux-mêmes ne sont pas touchés.");
        for (k, (t, d)) in TRACES.iter().enumerate() {
            ui.checkbox(&mut self.traces[k], *t).on_hover_text(*d);
        }
        if ui.add_enabled(self.traces.iter().any(|x| *x), egui::Button::new(RichText::new("🧽 Effacer").strong())).clicked() {
            self.bilan = effacer(self.traces);
        }
        if !self.bilan.is_empty() {
            ui.label(&self.bilan);
        }
        ui.weak("L'historique des navigateurs s'efface dans chaque navigateur avec Ctrl+Maj+Suppr.");
    }

    fn ui_jetables(&mut self, ui: &mut egui::Ui) {
        ui.label("Une adresse e-mail jetable sert à s'inscrire quelque part sans donner ta vraie adresse (concours, essai gratuit, site douteux). À ne jamais utiliser pour un compte important : n'importe qui peut lire une boîte jetable s'il devine son nom.");
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Nom de boîte :");
                ui.text_edit_singleline(&mut self.pseudo);
                if ui.button("🎲").clicked() {
                    self.pseudo = pseudo_hasard();
                }
            });
            let p: String = self.pseudo.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect::<String>().to_lowercase();
            for (dom, boite) in [("yopmail.com", format!("https://yopmail.com/fr/?login={p}")), ("maildrop.cc", format!("https://maildrop.cc/inbox/?mailbox={p}"))] {
                ui.horizontal(|ui| {
                    let a = format!("{p}@{dom}");
                    ui.label(RichText::new(&a).monospace().strong());
                    if ui.small_button("📋 Copier").clicked() {
                        ui.ctx().copy_text(a.clone());
                    }
                    if ui.small_button("📬 Ouvrir la boîte").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(boite));
                    }
                });
            }
        });
        ui.add_space(6.0);
        for (n, u, d) in SERVICES {
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(RichText::new(n).strong(), u);
                ui.label(d);
            });
        }
        ui.weak("Certains sites refusent les adresses jetables connues : essaie alors un autre service.");
    }
}

impl Outil for ViePrivee {
    fn nom(&self) -> &'static str {
        "🛡 Vie privée"
    }
    fn cat(&self) -> Cat {
        Cat::Reseau
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Vie privée");
        ui.horizontal_wrapped(|ui| {
            for (k, n) in ["🍪 Cookies d'un site", "📷 Webcam et micro", "🧪 Bac à sable", "🕵 Qui a utilisé le PC ?", "🧽 Effacer les traces", "📧 Adresses jetables"].iter().enumerate() {
                ui.selectable_value(&mut self.onglet, k, *n);
            }
        });
        ui.separator();
        match self.onglet {
            0 => self.ui_cookies(ui),
            1 => self.ui_media(ui),
            2 => self.ui_bac(ui),
            3 => self.ui_connexions(ui),
            4 => self.ui_traces(ui),
            _ => self.ui_jetables(ui),
        }
        if self.media.lock().unwrap().is_none() || self.connexions.lock().unwrap().is_none() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domaines_et_sites() {
        assert_eq!(domaine("https://www.Exemple.fr/page?x=1"), "exemple.fr");
        assert_eq!(domaine("meet.google.com"), "meet.google.com");
        let j: serde_json::Value = serde_json::json!({"profile": {"content_settings": {"exceptions": {
            "media_stream_camera": {"https://meet.google.com:443,*": {"setting": 1}, "https://x.com:443,*": {"setting": 2}},
            "media_stream_mic": {"https://meet.google.com:443,*": {"setting": 1}}}}}});
        let s = sites_media(&j);
        assert_eq!(s.len(), 3);
        assert!(s.contains(&("https://x.com:443".into(), "📷 caméra", false)));
        assert!(wsb(Path::new(r"C:\Users\a\Downloads\facture & co.pdf"), false).contains("facture &amp; co.pdf"));
    }
}
